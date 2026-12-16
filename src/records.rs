use crate::{
    db::AppState,
    handlers::{AppError, csrf, html, require, saved, text, work},
    models::*,
    views::Page,
};
use axum::{
    Form, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, header},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use postgres::{GenericClient, Row};

const APPS: &str = "/applications";
const TS: &str = "/ts-helpdesk";
pub const PAGE_SIZE: i64 = 50;
const TROUBLE_FILTER: &str = " WHERE ($1::bigint IS NULL OR t.application_id=$1) AND ($2='' OR strpos(lower(a.code || ' ' || a.name || ' ' || t.trouble || ' ' || t.troubleshooting),lower($2))>0)
 AND (NULLIF($3::text,'') IS NULL OR t.created_at >= (NULLIF($3,'')::date::timestamp AT TIME ZONE 'Asia/Bangkok'))
 AND (NULLIF($4::text,'') IS NULL OR t.created_at < ((NULLIF($4,'')::date+1)::timestamp AT TIME ZONE 'Asia/Bangkok'))";

pub(crate) fn validate_date_range(from: &str, to: &str) -> Result<(), AppError> {
    fn valid(value: &str) -> bool {
        if value.is_empty() {
            return true;
        }
        let b = value.as_bytes();
        if b.len() != 10
            || b[4] != b'-'
            || b[7] != b'-'
            || b.iter()
                .enumerate()
                .any(|(i, c)| i != 4 && i != 7 && !c.is_ascii_digit())
        {
            return false;
        }
        let year = value[..4].parse::<u32>().unwrap_or(0);
        let month = value[5..7].parse::<u32>().unwrap_or(0);
        let day = value[8..].parse::<u32>().unwrap_or(0);
        let days = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => {
                if year.is_multiple_of(400) || (year.is_multiple_of(4) && !year.is_multiple_of(100))
                {
                    29
                } else {
                    28
                }
            }
            _ => 0,
        };
        year > 0 && day > 0 && day <= days
    }
    if !valid(from) || !valid(to) {
        return Err(AppError::invalid(
            "Tanggal harus valid dengan format YYYY-MM-DD.",
        ));
    }
    if !from.is_empty() && !to.is_empty() && from > to {
        return Err(AppError::invalid(
            "Tanggal awal tidak boleh melewati tanggal akhir.",
        ));
    }
    Ok(())
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(APPS, get(applications_page))
        .route("/applications/new", get(application_new))
        .route("/applications/{id}/edit", get(application_edit))
        .route("/applications/save", post(application_save))
        .route("/applications/menus/save", post(application_menu_save))
        .route("/applications/delete", post(application_delete))
        .route(TS, get(troubles_page))
        .route("/ts-helpdesk/export", get(export_troubles))
        .route("/ts-helpdesk/new", get(trouble_new))
        .route("/ts-helpdesk/{id}", get(trouble_detail))
        .route("/ts-helpdesk/{id}/edit", get(trouble_edit))
        .route("/ts-helpdesk/save", post(trouble_save))
        .route("/ts-helpdesk/delete", post(trouble_delete))
}

pub fn applications(db: &mut impl GenericClient) -> Result<Vec<Application>, postgres::Error> {
    let knowledge: bool = db
        .query_one("SELECT to_regclass('knowledge') IS NOT NULL", &[])?
        .get(0);
    let usage = if knowledge {
        " + (SELECT COUNT(*) FROM knowledge k WHERE k.application_id=a.id)"
    } else {
        ""
    };
    let ticket_usage = if crate::tickets::installed(db)? {
        " + (SELECT COUNT(*) FROM tickets k WHERE k.application_id=a.id)"
    } else {
        ""
    };
    Ok(db.query(&format!("SELECT a.id,a.code,a.name,a.active,COUNT(t.id){usage}{ticket_usage} FROM applications a LEFT JOIN ts_helpdesk t ON t.application_id=a.id GROUP BY a.id ORDER BY a.code,a.id"),&[])?.iter().map(|r|Application{id:r.get(0),code:r.get(1),name:r.get(2),active:r.get(3),records:r.get(4)}).collect())
}

fn application(db: &mut impl GenericClient, id: i64) -> Result<Application, AppError> {
    applications(db)?
        .into_iter()
        .find(|a| a.id == id)
        .ok_or_else(AppError::missing)
}

fn trouble_row(r: &Row) -> Trouble {
    Trouble {
        ticket_id: r.get(10),
        id: r.get(0),
        application_id: r.get(1),
        application_code: r.get(2),
        application_name: r.get(3),
        trouble: r.get(4),
        troubleshooting: r.get(5),
        created_by: r.get(6),
        updated_by: r.get(7),
        created_at: r.get(8),
        updated_at: r.get(9),
    }
}

const TROUBLE_SELECT: &str =
    "SELECT t.id,t.application_id,a.code,a.name,t.trouble,t.troubleshooting,
    COALESCE(c.name,'User tidak tersedia'),COALESCE(e.name,'User tidak tersedia'),
    to_char(t.created_at AT TIME ZONE 'Asia/Bangkok','DD/MM/YYYY HH24:MI'),
    to_char(t.updated_at AT TIME ZONE 'Asia/Bangkok','DD/MM/YYYY HH24:MI'),t.ticket_id
    FROM ts_helpdesk t JOIN applications a ON a.id=t.application_id
    LEFT JOIN users c ON c.id=t.created_by LEFT JOIN users e ON e.id=t.updated_by";

fn trouble(db: &mut impl GenericClient, id: i64) -> Result<Trouble, AppError> {
    db.query_opt(&format!("{TROUBLE_SELECT} WHERE t.id=$1"), &[&id])?
        .as_ref()
        .map(trouble_row)
        .ok_or_else(AppError::missing)
}

fn code(value: &str) -> Result<String, AppError> {
    let code = value.trim().to_ascii_uppercase();
    if code.is_empty()
        || code.len() > 30
        || !code.as_bytes()[0].is_ascii_alphanumeric()
        || !code
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(AppError::invalid(
            "Kode aplikasi harus 1–30 karakter: huruf, angka, titik, underscore, atau tanda hubung; diawali huruf/angka.",
        ));
    }
    Ok(code)
}

fn multiline(value: &str, required: bool, max: usize, label: &str) -> Result<String, AppError> {
    let value = value.replace("\r\n", "\n");
    let value = value.trim();
    if (required && value.is_empty())
        || value.chars().count() > max
        || value
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\t'))
    {
        return Err(AppError::invalid(&format!(
            "{label} {}maksimal {max} karakter dan hanya boleh berisi teks.",
            if required { "wajib diisi, " } else { "" }
        )));
    }
    Ok(value.into())
}

async fn applications_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, APPS, false)?;
        let needle = text(&query.q, 0, 100, "Pencarian")?.to_lowercase();
        let rows = applications(db)?
            .into_iter()
            .filter(|a| {
                format!("{} {}", a.code, a.name)
                    .to_lowercase()
                    .contains(&needle)
            })
            .collect();
        let menus = db
            .query(
                "SELECT application_id,name FROM application_menus ORDER BY name",
                &[],
            )?
            .into_iter()
            .map(|r| KnowledgeMenu {
                application_id: r.get(0),
                name: r.get(1),
            })
            .collect();
        Ok(html(
            who,
            APPS,
            Page::Applications(rows, menus, query.q),
            query.notice,
        ))
    })
    .await
}

async fn application_new(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    application_form(state, headers, None).await
}
async fn application_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    application_form(state, headers, Some(id)).await
}
async fn application_form(
    state: AppState,
    headers: HeaderMap,
    id: Option<i64>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, APPS, true)?;
        let row = id.map(|id| application(db, id)).transpose()?;
        Ok(html(who, APPS, Page::ApplicationForm(row), None))
    })
    .await
}

async fn application_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<ApplicationForm>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, APPS, true)?;
        csrf(&who, &form.csrf)?;
        let code = code(&form.code)?;
        let name = text(&form.name, 2, 120, "Nama aplikasi")?;
        db.query_one(
            "SELECT pg_advisory_xact_lock(hashtext(current_schema() || '.applications')::bigint)",
            &[],
        )?;
        if form.id != 0 {
            application(db, form.id)?;
        }
        let duplicate: bool = db
            .query_one(
                "SELECT EXISTS(SELECT 1 FROM applications WHERE lower(code)=lower($1) AND id<>$2)",
                &[&code, &form.id],
            )?
            .get(0);
        if duplicate {
            return Err(AppError::invalid(
                "Kode aplikasi sudah digunakan. Pilih kode lain.",
            ));
        }
        let active = form.active == "on";
        if form.id == 0 {
            db.execute(
                "INSERT INTO applications(code,name,active) VALUES($1,$2,$3)",
                &[&code, &name, &active],
            )?;
        } else {
            db.execute(
                "UPDATE applications SET code=$1,name=$2,active=$3,updated_at=now() WHERE id=$4",
                &[&code, &name, &active, &form.id],
            )?;
        }
        Ok(saved(APPS))
    })
    .await
}

async fn application_menu_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<ApplicationMenuForm>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, APPS, true)?;
        csrf(&who, &form.csrf)?;
        application(db, form.application_id)?;
        let name = text(&form.name, 1, 120, "Menu aplikasi")?;
        db.execute(
            "INSERT INTO application_menus(application_id,name) VALUES($1,$2) ON CONFLICT(application_id,name) DO NOTHING",
            &[&form.application_id, &name],
        )?;
        Ok(Redirect::to("/applications?notice=menu_saved").into_response())
    })
    .await
}

async fn application_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<DeleteForm>,
) -> Result<Response, AppError> {
    work(state,move|db|{
        let who=require(db,&headers,APPS,true)?;
        csrf(&who,&form.csrf)?;
        db.query_one("SELECT pg_advisory_xact_lock(hashtext(current_schema() || '.applications')::bigint)",&[])?;
        // Lock the parent so a concurrent TS insertion cannot race the usage check.
        if db.query_opt("SELECT id FROM applications WHERE id=$1 FOR UPDATE",&[&form.id])?.is_none(){return Err(AppError::missing());}
        if application(db,form.id)?.records>0{return Err(AppError::invalid("Aplikasi sudah dipakai dalam TS, Knowledge atau tiket. Nonaktifkan aplikasi jika tidak dipakai lagi."));}
        db.execute("DELETE FROM applications WHERE id=$1",&[&form.id])?;
        Ok(saved(APPS))
    }).await
}

async fn troubles_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(mut query): Query<TroubleQuery>,
) -> Result<Response, AppError> {
    work(state,move|db|{
        let who=require(db,&headers,TS,false)?;
        query.q=text(&query.q,0,100,"Pencarian")?;
        validate_date_range(&query.date_from,&query.date_to)?;
        let application_id=query.application_id.filter(|id|*id>0);
        let filter=TROUBLE_FILTER;
        let summary=db.query_one(&format!("SELECT COUNT(*),COUNT(*) FILTER (WHERE btrim(t.troubleshooting)<>''),COUNT(DISTINCT t.application_id) FROM ts_helpdesk t JOIN applications a ON a.id=t.application_id {filter}"),&[&application_id,&query.q,&query.date_from,&query.date_to])?;
        let total:i64=summary.get(0);
        let page=query.page.unwrap_or(1).clamp(1,((total+PAGE_SIZE-1)/PAGE_SIZE).max(1));
        let records=db.query(&format!("{TROUBLE_SELECT} {filter} ORDER BY t.created_at DESC,t.id DESC LIMIT $5 OFFSET $6"),&[&application_id,&query.q,&query.date_from,&query.date_to,&PAGE_SIZE,&((page-1)*PAGE_SIZE)])?.iter().map(trouble_row).collect();
        let list=TroubleList{records,applications:applications(db)?,total,documented:summary.get(1),represented_applications:summary.get(2),query:query.clone(),page,ticket_module:crate::tickets::installed(db)?};
        Ok(html(who,TS,Page::Troubles(list),query.notice))
    }).await
}

fn csv_row(output: &mut String, fields: &[&str]) {
    for (index, value) in fields.iter().enumerate() {
        if index > 0 {
            output.push(',');
        }
        output.push('"');
        // Spreadsheet programs can execute formulas even in quoted CSV cells.
        if value.starts_with(['\t', '\r', '\n'])
            || value.trim_start().starts_with(['=', '+', '-', '@'])
        {
            output.push('\'');
        }
        output.push_str(&value.replace('"', "\"\""));
        output.push('"');
    }
    output.push_str("\r\n");
}

async fn export_troubles(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<TroubleQuery>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        require(db, &headers, TS, false)?;
        let needle = text(&query.q, 0, 100, "Pencarian")?;
        validate_date_range(&query.date_from, &query.date_to)?;
        let application = query.application_id.filter(|id| *id > 0);
        let mut output = String::from("\u{feff}");
        csv_row(
            &mut output,
            &[
                "ID TS",
                "Kode aplikasi",
                "Nama aplikasi",
                "Trouble",
                "Troubleshooting",
                "Dibuat oleh",
                "Waktu dibuat (UTC+7)",
                "Diubah oleh",
                "Waktu diubah (UTC+7)",
            ],
        );
        let rows = db.query(
            &format!("{TROUBLE_SELECT} {TROUBLE_FILTER} ORDER BY t.created_at DESC,t.id DESC"),
            &[&application, &needle, &query.date_from, &query.date_to],
        )?;
        for row in rows {
            let record = trouble_row(&row);
            csv_row(
                &mut output,
                &[
                    &record.id.to_string(),
                    &record.application_code,
                    &record.application_name,
                    &record.trouble,
                    &record.troubleshooting,
                    &record.created_by,
                    &record.created_at,
                    &record.updated_by,
                    &record.updated_at,
                ],
            );
        }
        Ok((
            [
                (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
                (
                    header::CONTENT_DISPOSITION,
                    "attachment; filename=\"laporan-ts-helpdesk.csv\"",
                ),
            ],
            output,
        )
            .into_response())
    })
    .await
}

async fn trouble_new(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    trouble_form(state, headers, None).await
}
async fn trouble_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    trouble_form(state, headers, Some(id)).await
}
async fn trouble_form(
    state: AppState,
    headers: HeaderMap,
    id: Option<i64>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, TS, true)?;
        let row = id.map(|id| trouble(db, id)).transpose()?;
        if row
            .as_ref()
            .is_some_and(|record| record.ticket_id.is_some())
        {
            return Err(AppError::invalid(
                "Catatan dari penyelesaian tiket hanya dapat dibaca.",
            ));
        }
        let apps = applications(db)?
            .into_iter()
            .filter(|a| a.active || row.as_ref().is_some_and(|r| r.application_id == a.id))
            .collect();
        Ok(html(who, TS, Page::TroubleForm(row, apps), None))
    })
    .await
}

async fn trouble_detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, TS, false)?;
        Ok(html(who, TS, Page::TroubleDetail(trouble(db, id)?), None))
    })
    .await
}

async fn trouble_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<TroubleForm>,
) -> Result<Response, AppError> {
    work(state,move|db|{
        let who=require(db,&headers,TS,true)?;
        csrf(&who,&form.csrf)?;
        let issue=multiline(&form.trouble,true,10000,"Trouble")?;
        let solution=multiline(&form.troubleshooting,false,20000,"Troubleshooting")?;
        let previous=if form.id==0{None}else{Some(trouble(db,form.id)?)};
        if previous.as_ref().is_some_and(|record| record.ticket_id.is_some()) {
            return Err(AppError::invalid("Catatan dari penyelesaian tiket hanya dapat dibaca."));
        }
        let app=db.query_opt("SELECT active FROM applications WHERE id=$1 FOR SHARE",&[&form.application_id])?.ok_or_else(||AppError::invalid("Aplikasi tidak ditemukan. Pilih aplikasi yang tersedia."))?;
        if !app.get::<_,bool>(0) && !previous.as_ref().is_some_and(|r|r.application_id==form.application_id){return Err(AppError::invalid("Aplikasi nonaktif tidak dapat dipilih untuk catatan baru."));}
        let id=if form.id==0 {
            db.query_one("INSERT INTO ts_helpdesk(application_id,trouble,troubleshooting,created_by,updated_by) VALUES($1,$2,$3,$4,$4) RETURNING id",&[&form.application_id,&issue,&solution,&who.user.id])?.get::<_,i64>(0)
        }else{
            if db.execute("UPDATE ts_helpdesk SET application_id=$1,trouble=$2,troubleshooting=$3,updated_by=$4,updated_at=now() WHERE id=$5",&[&form.application_id,&issue,&solution,&who.user.id,&form.id])?==0{return Err(AppError::missing());}
            form.id
        };
        Ok(Redirect::to(&format!("/ts-helpdesk/{id}")).into_response())
    }).await
}

async fn trouble_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<DeleteForm>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, TS, true)?;
        csrf(&who, &form.csrf)?;
        if trouble(db, form.id)?.ticket_id.is_some() {
            return Err(AppError::invalid(
                "Catatan dari penyelesaian tiket tidak dapat dihapus.",
            ));
        }
        if db.execute("DELETE FROM ts_helpdesk WHERE id=$1", &[&form.id])? == 0 {
            return Err(AppError::missing());
        }
        Ok(saved(TS))
    })
    .await
}

pub fn apply_schema(
    pool: &crate::config::Pool,
    schema: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut client = pool.get()?;
    let mut tx = client.transaction()?;
    tx.batch_execute(&format!("SET LOCAL search_path TO \"{schema}\",pg_catalog"))?;
    tx.batch_execute(include_str!("../migrations/004_helpdesk_records.sql"))?;
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn date_filters_validate_calendar_and_range() {
        for (from, to) in [
            ("", ""),
            ("2024-02-29", "2024-02-29"),
            ("2026-01-31", ""),
            ("", "2026-04-30"),
        ] {
            assert!(super::validate_date_range(from, to).is_ok());
        }
        for (from, to) in [
            ("2026-02-29", ""),
            ("2026-04-31", ""),
            ("2026-01-02", "2026-01-01"),
            ("2026-1-01", ""),
            ("é026-01-01", ""),
            ("2026-01-01' OR true--", ""),
        ] {
            assert!(super::validate_date_range(from, to).is_err());
        }
    }
    use super::*;
    #[test]
    fn csv_preserves_multiline_quotes_and_blocks_spreadsheet_formulas() {
        let mut output = String::new();
        csv_row(
            &mut output,
            &[
                "Aplikasi, WMS",
                "Baris \"satu\"\nBaris dua",
                "=1+1",
                "  @SUM(A1)",
                "Normal",
            ],
        );
        assert_eq!(
            output,
            "\"Aplikasi, WMS\",\"Baris \"\"satu\"\"\nBaris dua\",\"'=1+1\",\"'  @SUM(A1)\",\"Normal\"\r\n"
        );
        let mut controls = String::new();
        csv_row(&mut controls, &["\t=1", "-2", "+2", "é 日本"]);
        assert_eq!(controls, "\"'\t=1\",\"'-2\",\"'+2\",\"é 日本\"\r\n");
    }
    #[test]
    fn validates_codes_and_preserves_multiline_notes() {
        assert_eq!(code(" wms-dev ").unwrap(), "WMS-DEV");
        assert!(code("bad code").is_err());
        assert!(code("<script>").is_err());
        assert_eq!(
            multiline(" Baris 1\r\nBaris 2 ", true, 100, "Trouble").unwrap(),
            "Baris 1\nBaris 2"
        );
        assert!(multiline(" \n ", true, 100, "Trouble").is_err());
        assert!(multiline("a\0b", true, 100, "Trouble").is_err());
        assert_eq!(multiline("", false, 100, "Troubleshooting").unwrap(), "");
    }
}
