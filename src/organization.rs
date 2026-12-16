use crate::{
    db::{self, AppState},
    handlers::{AppError, csrf, html, require, saved, text, work},
    models::{Identity, PageQuery},
    views::Page,
};
use axum::{
    Form, Router,
    extract::{OriginalUri, Path, Query, State},
    http::HeaderMap,
    response::Response,
    routing::{get, post},
};
use leptos::prelude::*;
use postgres::GenericClient;

pub const DIVISIONS: &str = "/divisions";
pub const JOB_TITLES: &str = "/job-titles";

#[derive(Clone)]
pub struct Choice {
    id: i64,
    label: String,
}
pub struct Options {
    pub divisions: Vec<Choice>,
    pub job_titles: Vec<Choice>,
}

pub fn options(db: &mut impl GenericClient) -> Result<Options, postgres::Error> {
    fn choices(db: &mut impl GenericClient, table: &str) -> Result<Vec<Choice>, postgres::Error> {
        Ok(db
            .query(
                &format!("SELECT id,code || ' - ' || name FROM {table} ORDER BY code"),
                &[],
            )?
            .into_iter()
            .map(|r| Choice {
                id: r.get(0),
                label: r.get(1),
            })
            .collect())
    }
    Ok(Options {
        divisions: choices(db, "divisions")?,
        job_titles: choices(db, "job_titles")?,
    })
}

pub fn selection(
    db: &mut impl GenericClient,
    table: &str,
    value: Option<i64>,
) -> Result<Option<i64>, AppError> {
    let Some(id) = value.filter(|id| *id != 0) else {
        return Ok(None);
    };
    db.query_opt(&format!("SELECT id FROM {table} WHERE id=$1"), &[&id])?
        .map(|row| Some(row.get(0)))
        .ok_or_else(|| AppError::invalid("Divisi atau jabatan yang dipilih tidak ditemukan."))
}

pub fn select(
    label: &'static str,
    name: &'static str,
    options: Vec<Choice>,
    current: Option<i64>,
    legacy: String,
) -> impl IntoView {
    let empty = if current.is_none() && !legacy.is_empty() {
        legacy
    } else {
        "Belum dipilih".into()
    };
    view! {
        <div class="field"><label for=name>{label}</label><select id=name name=name>
            <option value="0" selected=current.is_none()>{empty}</option>
            {options.into_iter().map(|o| view! { <option value=o.id selected=current==Some(o.id)>{o.label}</option> }).collect_view()}
        </select></div>
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Division,
    JobTitle,
}
impl Kind {
    fn from_uri(uri: &axum::http::Uri) -> Self {
        if uri.path().starts_with(DIVISIONS) {
            Self::Division
        } else {
            Self::JobTitle
        }
    }
    fn path(self) -> &'static str {
        match self {
            Self::Division => DIVISIONS,
            Self::JobTitle => JOB_TITLES,
        }
    }
    fn title(self) -> &'static str {
        match self {
            Self::Division => "Master Divisi",
            Self::JobTitle => "Master Jabatan",
        }
    }
    fn division(self) -> bool {
        matches!(self, Self::Division)
    }
}

#[derive(Default)]
struct Entry {
    id: i64,
    code: String,
    name: String,
    supervisor: Option<i64>,
    manager: Option<i64>,
    supervisor_name: String,
    manager_name: String,
}
enum Content {
    List(Vec<Entry>),
    Form(Entry, Vec<Choice>, Vec<Choice>),
}
pub struct MasterPage {
    kind: Kind,
    content: Content,
}
impl MasterPage {
    pub fn title(&self) -> &'static str {
        self.kind.title()
    }
}

fn entries(db: &mut impl GenericClient, kind: Kind) -> Result<Vec<Entry>, AppError> {
    let sql = if kind.division() {
        "SELECT d.id,d.code,d.name,d.supervisor_id,d.manager_id,COALESCE(s.name,''),COALESCE(m.name,'')
         FROM divisions d LEFT JOIN users s ON s.id=d.supervisor_id LEFT JOIN users m ON m.id=d.manager_id ORDER BY d.code"
    } else {
        "SELECT id,code,name,NULL::bigint,NULL::bigint,''::text,''::text FROM job_titles ORDER BY code"
    };
    Ok(db
        .query(sql, &[])?
        .into_iter()
        .map(|r| Entry {
            id: r.get(0),
            code: r.get(1),
            name: r.get(2),
            supervisor: r.get(3),
            manager: r.get(4),
            supervisor_name: r.get(5),
            manager_name: r.get(6),
        })
        .collect())
}

#[derive(serde::Deserialize)]
struct MasterForm {
    id: i64,
    code: String,
    name: String,
    csrf: String,
    supervisor_id: Option<i64>,
    manager_id: Option<i64>,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route(DIVISIONS, get(list))
        .route("/divisions/new", get(new))
        .route("/divisions/{id}/edit", get(edit))
        .route("/divisions/save", post(save))
        .route(JOB_TITLES, get(list))
        .route("/job-titles/new", get(new))
        .route("/job-titles/{id}/edit", get(edit))
        .route("/job-titles/save", post(save))
}

async fn list(
    State(state): State<AppState>,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    let kind = Kind::from_uri(&uri);
    work(state, move |db| {
        let who = require(db, &headers, kind.path(), false)?;
        let page = MasterPage {
            kind,
            content: Content::List(entries(db, kind)?),
        };
        Ok(html(
            who,
            kind.path(),
            Page::Organization(page),
            query.notice,
        ))
    })
    .await
}
async fn new(
    State(state): State<AppState>,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    editor(state, headers, Kind::from_uri(&uri), None).await
}
async fn edit(
    State(state): State<AppState>,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    editor(state, headers, Kind::from_uri(&uri), Some(id)).await
}

async fn editor(
    state: AppState,
    headers: HeaderMap,
    kind: Kind,
    id: Option<i64>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, kind.path(), true)?;
        let entry = match id {
            Some(id) => entries(db, kind)?
                .into_iter()
                .find(|row| row.id == id)
                .ok_or_else(AppError::missing)?,
            None => Entry::default(),
        };
        let eligible = if kind.division() && entry.id != 0 {
            db::users(db)?
        } else {
            Vec::new()
        };
        let candidates = |code| {
            eligible
                .iter()
                .filter(|u| {
                    u.active && u.division_id == id && u.job_title_id == code && code.is_some()
                })
                .map(|u| Choice {
                    id: u.id,
                    label: format!("{} ({})", u.name, u.email),
                })
                .collect()
        };
        let title_id =
            |db: &mut postgres::Transaction<'_>, code: &str| -> Result<Option<i64>, AppError> {
                Ok(db
                    .query_opt("SELECT id FROM job_titles WHERE code=$1", &[&code])?
                    .map(|row| row.get(0)))
            };
        let supervisors = candidates(title_id(db, "SPV")?);
        let managers = candidates(title_id(db, "MGR")?);
        let page = MasterPage {
            kind,
            content: Content::Form(entry, supervisors, managers),
        };
        Ok(html(who, kind.path(), Page::Organization(page), None))
    })
    .await
}

async fn save(
    State(state): State<AppState>,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    Form(form): Form<MasterForm>,
) -> Result<Response, AppError> {
    let kind = Kind::from_uri(&uri);
    work(state,move |db| {
        let who=require(db,&headers,kind.path(),true)?;
        csrf(&who,&form.csrf)?;
        let code=text(&form.code,1,20,"Kode")?.to_ascii_uppercase();
        if !code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
            return Err(AppError::invalid("Kode hanya boleh berisi huruf, angka, tanda hubung, atau garis bawah."));
        }
        let name=text(&form.name,2,100,"Nama")?;
        let changed=match (kind,form.id) {
            (Kind::Division,0)=>db.execute("INSERT INTO divisions(code,name) VALUES($1,$2) ON CONFLICT(code) DO NOTHING",&[&code,&name])?,
            (Kind::JobTitle,0)=>db.execute("INSERT INTO job_titles(code,name) VALUES($1,$2) ON CONFLICT(code) DO NOTHING",&[&code,&name])?,
            (Kind::JobTitle,id)=>db.execute("UPDATE job_titles SET name=$1 WHERE id=$2",&[&name,&id])?,
            (Kind::Division,id)=>{
                let supervisor=form.supervisor_id.filter(|id| *id!=0);
                let manager=form.manager_id.filter(|id| *id!=0);
                for (user, job) in [(supervisor,"SPV"),(manager,"MGR")] {
                    if let Some(user)=user {
                        let valid=db.query_opt("SELECT u.id FROM users u JOIN job_titles j ON j.id=u.job_title_id WHERE u.id=$1 AND u.division_id=$2 AND u.active AND j.code=$3 FOR SHARE OF u",&[&user,&id,&job])?;
                        if valid.is_none() { return Err(AppError::invalid("Pilih approver aktif dari divisi ini dengan jabatan yang sesuai.")); }
                    }
                }
                db.execute("UPDATE divisions SET name=$1,supervisor_id=$2,manager_id=$3 WHERE id=$4",&[&name,&supervisor,&manager,&id])?
            }
        };
        if changed==0 {
            return Err(if form.id==0 { AppError::invalid("Kode tersebut sudah digunakan.") } else { AppError::missing() });
        }
        Ok(saved(kind.path()))
    }).await
}

pub fn view(who: &Identity, page: MasterPage) -> AnyView {
    let path = page.kind.path();
    let division = page.kind.division();
    let editable = who.can_edit(path);
    match page.content {
        Content::List(rows)=>view! {
            <div class="toolbar">{editable.then(||view! { <a class="button primary" href=format!("{path}/new")>{if division {"Tambah divisi"} else {"Tambah jabatan"}}</a> })}</div>
            <section class="panel table-panel"><div class="table-scroll" role="region" aria-label=page.kind.title() tabindex="0">
            <table><thead><tr><th scope="col">"Kode"</th><th scope="col">"Nama"</th>
                {division.then(||view! { <th scope="col">"SPV"</th><th scope="col">"Manajer"</th> })}
                {editable.then(||view! { <th scope="col">"Tindakan"</th> })}
            </tr></thead><tbody>{rows.into_iter().map(|r|view! { <tr><td>{r.code}</td><td>{r.name}</td>
                {division.then(||view! { <td>{r.supervisor_name}</td><td>{r.manager_name}</td> })}
                {editable.then(||view! { <td><a class="text-button" href=format!("{path}/{}/edit",r.id)>"Edit"</a></td> })}
            </tr> }).collect_view()}</tbody></table></div></section>
        }.into_any(),
        Content::Form(r, supervisors, managers)=>view! {
            <form class="panel editor-form narrow-form" method="post" action=format!("{path}/save")>
                <input type="hidden" name="csrf" value=who.csrf.clone()/><input type="hidden" name="id" value=r.id/>
                <div class="field"><label for="master-code">"Kode"</label><input id="master-code" name="code" required maxlength="20" value=r.code readonly=r.id!=0/></div>
                <div class="field"><label for="master-name">"Nama"</label><input id="master-name" name="name" required maxlength="100" value=r.name/></div>
                {(division && r.id!=0).then(||view! {
                    {select("SPV","supervisor_id",supervisors,r.supervisor,String::new())}
                    {select("Manajer","manager_id",managers,r.manager,String::new())}
                    <p class="field-hint">"Atur divisi dan jabatan akun approver di Master User agar akun muncul di sini. Jika divisi selain IT hanya punya SPV, biarkan Manajer kosong."</p>
                })}
                {crate::views::form_actions(path,"Simpan")}
            </form>
        }.into_any(),
    }
}
