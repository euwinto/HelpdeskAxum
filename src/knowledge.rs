use crate::{
    db::AppState,
    handlers::{AppError, csrf, html, require, text, work},
    models::*,
    records,
    views::Page,
};
use axum::{
    Form, Router,
    extract::{DefaultBodyLimit, Path, Query, State},
    http::HeaderMap,
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use postgres::{GenericClient, Row};

const MENU: &str = "/knowledge";
const SELECT: &str = "SELECT k.id,k.application_id,a.code,a.name,am.name,k.title,k.content,
 COALESCE(c.name,'User tidak tersedia'),COALESCE(e.name,'User tidak tersedia'),
 to_char(k.created_at AT TIME ZONE 'Asia/Bangkok','DD/MM/YYYY HH24:MI:SS'),
 to_char(k.updated_at AT TIME ZONE 'Asia/Bangkok','DD/MM/YYYY HH24:MI:SS')
 FROM knowledge k JOIN applications a ON a.id=k.application_id
 LEFT JOIN application_menus am ON am.id=k.menu_id
 LEFT JOIN users c ON c.id=k.created_by LEFT JOIN users e ON e.id=k.updated_by";

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(MENU, get(list))
        .route("/knowledge/new", get(new))
        .route("/knowledge/{id}", get(detail))
        .route("/knowledge/{id}/edit", get(edit))
        .route(
            "/knowledge/save",
            post(save).layer(DefaultBodyLimit::max(2 * 1024 * 1024)),
        )
        .route("/knowledge/delete", post(delete))
}
fn row(r: &Row) -> Knowledge {
    Knowledge {
        id: r.get(0),
        application_id: r.get(1),
        application_code: r.get(2),
        application_name: r.get(3),
        menu: r.get(4),
        title: r.get(5),
        content: r.get(6),
        created_by: r.get(7),
        updated_by: r.get(8),
        created_at: r.get(9),
        updated_at: r.get(10),
    }
}
fn find(db: &mut impl GenericClient, id: i64) -> Result<Knowledge, AppError> {
    db.query_opt(&format!("{SELECT} WHERE k.id=$1"), &[&id])?
        .as_ref()
        .map(row)
        .ok_or_else(AppError::missing)
}
async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(mut query): Query<TroubleQuery>,
) -> Result<Response, AppError> {
    work(state,move|db|{
        let who=require(db,&headers,MENU,false)?;
        query.q=text(&query.q,0,100,"Pencarian")?;
        let application=query.application_id.filter(|id|*id>0);
        let filter=" WHERE ($1::bigint IS NULL OR k.application_id=$1) AND ($2='' OR strpos(lower(k.title || ' ' || k.content || ' ' || a.code || ' ' || a.name || ' ' || COALESCE(am.name,'')),lower($2))>0)";
        let total:i64=db.query_one(&format!("SELECT COUNT(*) FROM knowledge k JOIN applications a ON a.id=k.application_id LEFT JOIN application_menus am ON am.id=k.menu_id {filter}"),&[&application,&query.q])?.get(0);
        let page=query.page.unwrap_or(1).clamp(1,((total+49)/50).max(1));
        let rows=db.query(&format!("{SELECT} {filter} ORDER BY k.updated_at DESC,k.id DESC LIMIT 50 OFFSET $3"),&[&application,&query.q,&((page-1)*50)])?.iter().map(row).collect();
        let apps=records::applications(db)?;
        let menus=db.query("SELECT application_id,name FROM application_menus ORDER BY name",&[])?.into_iter().map(|r|KnowledgeMenu{application_id:r.get(0),name:r.get(1)}).collect();
        let notice=query.notice.clone();
        Ok(html(who,MENU,Page::KnowledgeList(KnowledgeList{rows,applications:apps,menus,query,total,page}),notice))
    }).await
}
async fn new(State(state): State<AppState>, headers: HeaderMap) -> Result<Response, AppError> {
    editor(state, headers, None).await
}
async fn edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    editor(state, headers, Some(id)).await
}
async fn editor(
    state: AppState,
    headers: HeaderMap,
    id: Option<i64>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, MENU, true)?;
        let entry = id.map(|id| find(db, id)).transpose()?;
        let apps = records::applications(db)?
            .into_iter()
            .filter(|a| a.active || entry.as_ref().is_some_and(|k| k.application_id == a.id))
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
            MENU,
            Page::KnowledgeForm(entry, apps, menus),
            None,
        ))
    })
    .await
}
async fn detail(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, MENU, false)?;
        Ok(html(who, MENU, Page::KnowledgeDetail(find(db, id)?), None))
    })
    .await
}
fn content(value: &str) -> Result<String, AppError> {
    let normalized = value.replace("\r\n", "\n");
    let value = normalized.trim();
    if value.is_empty()
        || value.chars().count() > 100000
        || value
            .chars()
            .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err(AppError::invalid(
            "Isi knowledge wajib diisi, maksimal 100.000 karakter, tanpa karakter kontrol.",
        ));
    }
    Ok(value.into())
}
async fn save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<KnowledgeForm>,
) -> Result<Response, AppError> {
    work(state,move|db|{
        let who=require(db,&headers,MENU,true)?;
        csrf(&who,&form.csrf)?;
        let title=text(&form.title,1,200,"Judul knowledge")?;
        let content=content(&form.content)?;
        let menu_name=text(&form.menu,1,120,"Menu")?;
        let previous=if form.id==0{None}else{Some(find(db,form.id)?)};
        let app=db.query_opt("SELECT active FROM applications WHERE id=$1 FOR SHARE",&[&form.application_id])?.ok_or_else(||AppError::invalid("Aplikasi tidak ditemukan."))?;
        if !app.get::<_,bool>(0)&&!previous.as_ref().is_some_and(|k|k.application_id==form.application_id){return Err(AppError::invalid("Pilih aplikasi aktif untuk knowledge baru."));}
        let menu_id:Option<i64>=Some(db.query_one("INSERT INTO application_menus(application_id,name) VALUES($1,$2) ON CONFLICT(application_id,name) DO UPDATE SET name=EXCLUDED.name RETURNING id",&[&form.application_id,&menu_name])?.get(0));
        let id=if form.id==0 {
            db.query_one("INSERT INTO knowledge(application_id,menu_id,title,content,created_by,updated_by) VALUES($1,$2,$3,$4,$5,$5) RETURNING id",&[&form.application_id,&menu_id,&title,&content,&who.user.id])?.get::<_,i64>(0)
        }else{
            if db.execute("UPDATE knowledge SET application_id=$1,menu_id=$2,title=$3,content=$4,updated_by=$5,updated_at=now() WHERE id=$6",&[&form.application_id,&menu_id,&title,&content,&who.user.id,&form.id])?==0{return Err(AppError::missing());}
            form.id
        };
        Ok(Redirect::to(&format!("/knowledge/{id}")).into_response())
    }).await
}

async fn delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<DeleteForm>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, MENU, true)?;
        csrf(&who, &form.csrf)?;
        if db.execute("DELETE FROM knowledge WHERE id=$1", &[&form.id])? == 0 {
            return Err(AppError::missing());
        }
        Ok(Redirect::to("/knowledge?notice=deleted").into_response())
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
    tx.batch_execute(include_str!("../migrations/005_knowledge.sql"))?;
    tx.batch_execute(include_str!("../migrations/018_knowledge_menus.sql"))?;
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_content_preserves_formatting_and_rejects_invalid_input() {
        assert_eq!(content(" Judul\r\n**Bold** ").unwrap(), "Judul\n**Bold**");
        assert!(content(&"a".repeat(100000)).is_ok());
        assert!(content(&"a".repeat(100001)).is_err());
        assert!(content(" \n").is_err());
        assert!(content("x\0").is_err());
    }
}
