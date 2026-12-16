use crate::{
    auth,
    db::{self, AppState},
    models::*,
    views::{self, Page},
};
use axum::{
    Form, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use postgres::{GenericClient, Transaction};
use std::collections::HashMap;
use tower_http::{services::ServeDir, set_header::SetResponseHeaderLayer};

#[derive(Debug)]
pub struct AppError(pub StatusCode, pub String);

impl AppError {
    pub(crate) fn invalid(message: &str) -> Self {
        Self(StatusCode::UNPROCESSABLE_ENTITY, message.into())
    }
    fn forbidden() -> Self {
        Self(
            StatusCode::FORBIDDEN,
            "Role kamu tidak memiliki izin untuk tindakan ini.".into(),
        )
    }
    pub(crate) fn missing() -> Self {
        Self(
            StatusCode::NOT_FOUND,
            "Data atau halaman yang diminta tidak ditemukan.".into(),
        )
    }
}

impl From<postgres::Error> for AppError {
    fn from(error: postgres::Error) -> Self {
        eprintln!("Database error: {error}");
        Self(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Data belum dapat diproses. Coba lagi atau hubungi administrator.".into(),
        )
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        if self.0 == StatusCode::UNAUTHORIZED {
            return Redirect::to("/login").into_response();
        }
        (
            self.0,
            Html(views::error_document(self.0.as_u16(), &self.1)),
        )
            .into_response()
    }
}

pub(crate) async fn work<F>(state: AppState, f: F) -> Result<Response, AppError>
where
    F: FnOnce(&mut Transaction<'_>) -> Result<Response, AppError> + Send + 'static,
{
    work_data(state, f).await
}

async fn work_data<T: Send + 'static, F>(state: AppState, f: F) -> Result<T, AppError>
where
    F: FnOnce(&mut Transaction<'_>) -> Result<T, AppError> + Send + 'static,
{
    tokio::task::spawn_blocking(move || {
        let mut client = state.pool.get().map_err(|_| {
            AppError(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Penyimpanan sedang tidak tersedia.".into(),
            )
        })?;
        let mut tx = client.transaction()?;
        tx.batch_execute(&format!(
            "SET LOCAL search_path TO \"{}\", pg_catalog",
            state.schema
        ))?;
        let response = f(&mut tx)?;
        tx.commit()?;
        Ok(response)
    })
    .await
    .map_err(|_| {
        AppError(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Permintaan belum dapat diproses.".into(),
        )
    })?
}

fn signed_in(db: &mut impl GenericClient, headers: &HeaderMap) -> Result<Identity, AppError> {
    auth::identity(db, headers)?.ok_or(AppError(StatusCode::UNAUTHORIZED, String::new()))
}

pub(crate) fn require(
    db: &mut impl GenericClient,
    headers: &HeaderMap,
    path: &str,
    edit: bool,
) -> Result<Identity, AppError> {
    let who = signed_in(db, headers)?;
    if if edit {
        who.can_edit(path)
    } else {
        who.can_read(path)
    } {
        Ok(who)
    } else {
        Err(AppError::forbidden())
    }
}

pub(crate) fn csrf(who: &Identity, token: &str) -> Result<(), AppError> {
    if auth::csrf_matches(&who.csrf, token) {
        Ok(())
    } else {
        Err(AppError(
            StatusCode::FORBIDDEN,
            "Form sudah tidak berlaku. Muat ulang halaman lalu coba kembali.".into(),
        ))
    }
}

pub(crate) fn html(who: Identity, path: &str, page: Page, notice: Option<String>) -> Response {
    Html(views::document(who, path, page, notice)).into_response()
}

pub(crate) fn saved(path: &str) -> Response {
    Redirect::to(&format!("{path}?notice=saved")).into_response()
}

pub(crate) fn text(value: &str, min: usize, max: usize, label: &str) -> Result<String, AppError> {
    let value = value.trim();
    if value.chars().count() < min
        || value.chars().count() > max
        || value.chars().any(char::is_control)
    {
        return Err(AppError::invalid(&format!(
            "{label} harus sepanjang {min} sampai {max} karakter dan tidak mengandung karakter kontrol."
        )));
    }
    Ok(value.into())
}

fn password(value: &str) -> Result<(), AppError> {
    if value.len() < 12 || value.len() > 128 {
        return Err(AppError::invalid(
            "Password harus sepanjang 12 sampai 128 byte.",
        ));
    }
    Ok(())
}

fn email(value: &str) -> Result<String, AppError> {
    let value = value.trim().to_lowercase();
    let valid = value.split_once('@').is_some_and(|(name, host)| {
        !name.is_empty()
            && host.contains('.')
            && !host.starts_with('.')
            && !host.ends_with('.')
            && !host.contains('@')
    });
    if !valid
        || value.len() > 254
        || value.chars().any(char::is_whitespace)
        || value.chars().any(char::is_control)
    {
        return Err(AppError::invalid("Masukkan alamat email yang valid."));
    }
    Ok(value)
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/",get(dashboard))
        .route("/login",get(login_page).post(login))
        .route("/logout",post(logout))
        .route("/users",get(users_page))
        .route("/users/new",get(user_new))
        .route("/users/{id}/edit",get(user_edit))
        .route("/users/save",post(user_save))
        .route("/users/delete",post(user_delete))
        .route("/roles",get(roles_page))
        .route("/roles/new",get(role_new))
        .route("/roles/{id}/edit",get(role_edit))
        .route("/roles/save",post(role_save))
        .route("/roles/delete",post(role_delete))
        .route("/roles/{id}/permissions",get(permissions_page).post(permissions_save))
        .route("/menus",get(menus_page))
        .route("/menus/new",get(menu_new))
        .route("/menus/{id}/edit",get(menu_edit))
        .route("/menus/save",post(menu_save))
        .route("/menus/delete",post(menu_delete))
        .route("/profile",get(profile_page))
        .route("/profile/password",post(password_save))
        .route("/workspace/{slug}",get(workspace_page))
        .merge(crate::records::routes())
        .merge(crate::knowledge::routes())
        .merge(crate::tickets::routes())
        .merge(crate::organization::routes())
        .nest_service("/assets",ServeDir::new("public"))
        .fallback(not_found)
        .layer(axum::extract::DefaultBodyLimit::max(64*1024))
        .layer(SetResponseHeaderLayer::overriding(header::CACHE_CONTROL,HeaderValue::from_static("no-store")))
        .layer(SetResponseHeaderLayer::overriding(header::X_CONTENT_TYPE_OPTIONS,HeaderValue::from_static("nosniff")))
        .layer(SetResponseHeaderLayer::overriding(header::REFERRER_POLICY,HeaderValue::from_static("no-referrer")))
        .layer(SetResponseHeaderLayer::overriding(header::CONTENT_SECURITY_POLICY,HeaderValue::from_static("default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; frame-ancestors 'none'; base-uri 'self'; form-action 'self'")))
        .with_state(state)
}

async fn not_found() -> AppError {
    AppError::missing()
}

async fn login_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    let secure = state.secure_cookie;
    work(state, move |db| {
        if auth::identity(db, &headers)?.is_some() {
            return Ok(Redirect::to("/").into_response());
        }
        let (token, csrf) = auth::new_session(db, None)?;
        let mut response =
            Html(views::login_document(&csrf, query.notice.as_deref())).into_response();
        response.headers_mut().insert(
            header::SET_COOKIE,
            auth::cookie(&token, secure).parse().unwrap(),
        );
        Ok(response)
    })
    .await
}

async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<LoginForm>,
) -> Result<Response, AppError> {
    let secure = state.secure_cookie;
    work(state,move |db| {
        let Some((_,csrf)) = auth::session(db,&headers)? else { return Ok(Redirect::to("/login?notice=expired").into_response()); };
        if !auth::csrf_matches(&csrf,&form.csrf) { return Err(AppError::forbidden()); }
        let address = form.email.trim().to_lowercase();
        if address.len()>254 || form.password.len()>128 { return Ok(Redirect::to("/login?notice=invalid").into_response()); }
        db.query_one("SELECT pg_advisory_xact_lock(hashtext($1)::bigint)",&[&format!("login:{address}")])?;
        db.execute("DELETE FROM login_attempts WHERE since<$1",&[&(auth::now()-900)])?;
        let attempts: i64 = db.query_opt("SELECT attempts FROM login_attempts WHERE email=$1",&[&address])?.map(|r|r.get(0)).unwrap_or(0);
        if attempts>=5 { return Err(AppError(StatusCode::TOO_MANY_REQUESTS,"Terlalu banyak percobaan login untuk email ini. Coba kembali dalam 15 menit.".into())); }
        let candidate: Option<(i64,Option<String>,bool)> = db.query_opt("SELECT id,password_hash,active FROM users WHERE lower(email)=$1",&[&address])?.map(|r|(r.get(0),r.get(1),r.get(2)));
        // A fixed valid dummy hash avoids skipping the expensive password check for unknown accounts.
        let dummy = "$argon2id$v=19$m=19456,t=2,p=1$c29tZXNhbHQxMjM0NTY3OA$ChX1cO2ux6vtMBRNwXTjlZQBKvSTU8jPy3zpmhxX0j8";
        let hash = candidate.as_ref().and_then(|(_,h,_)|h.as_deref()).unwrap_or(dummy);
        let verified = auth::verify_password(&form.password,hash);
        let Some((id,Some(_),true)) = candidate.filter(|_| verified) else {
            db.execute("INSERT INTO login_attempts(email,attempts,since) VALUES($1,1,$2) ON CONFLICT(email) DO UPDATE SET attempts=login_attempts.attempts+1",&[&address,&auth::now()])?;
            return Ok(Redirect::to("/login?notice=invalid").into_response());
        };
        db.execute("DELETE FROM login_attempts WHERE email=$1",&[&address])?;
        if let Some(token) = auth::cookie_token(&headers) { db.execute("DELETE FROM sessions WHERE token_hash=$1",&[&auth::token_hash(&token)])?; }
        let (token,_) = auth::new_session(db,Some(id))?;
        let user = db::user(db,id)?.ok_or_else(AppError::missing)?;
        let destination = db::permissions(db,user.role_id)?.into_iter().find(|p|p.menu.active && p.show && p.read).map(|p|p.menu.path).unwrap_or_else(||"/profile".into());
        let mut response = Redirect::to(&destination).into_response();
        response.headers_mut().insert(header::SET_COOKIE,auth::cookie(&token,secure).parse().unwrap());
        Ok(response)
    }).await
}

async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<CsrfForm>,
) -> Result<Response, AppError> {
    let secure = state.secure_cookie;
    work(state, move |db| {
        let who = signed_in(db, &headers)?;
        csrf(&who, &form.csrf)?;
        if let Some(token) = auth::cookie_token(&headers) {
            db.execute(
                "DELETE FROM sessions WHERE token_hash=$1",
                &[&auth::token_hash(&token)],
            )?;
        }
        let mut response = Redirect::to("/login?notice=logout").into_response();
        response.headers_mut().insert(
            header::SET_COOKIE,
            format!(
                "helpdesk_session=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{}",
                if secure { "; Secure" } else { "" }
            )
            .parse()
            .unwrap(),
        );
        Ok(response)
    })
    .await
}

async fn dashboard(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, "/", false)?;
        let counts = if who.can_read("/users") && who.can_read("/roles") && who.can_read("/menus") {
            Some((
                db.query_one("SELECT COUNT(*) FROM users WHERE active=true", &[])?
                    .get(0),
                db.query_one("SELECT COUNT(*) FROM roles", &[])?.get(0),
                db.query_one("SELECT COUNT(*) FROM menus WHERE active=true", &[])?
                    .get(0),
            ))
        } else {
            None
        };
        Ok(html(who, "/", Page::Dashboard(counts), None))
    })
    .await
}

async fn users_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, "/users", false)?;
        let needle = query.q.to_lowercase();
        let users = db::users(db)?
            .into_iter()
            .filter(|u| {
                format!(
                    "{} {} {} {} {}",
                    u.name, u.email, u.role_name, u.division, u.job_title
                )
                .to_lowercase()
                .contains(&needle)
            })
            .collect();
        Ok(html(
            who,
            "/users",
            Page::Users(users, query.q),
            query.notice,
        ))
    })
    .await
}

async fn user_new(State(state): State<AppState>, headers: HeaderMap) -> Result<Response, AppError> {
    user_form(state, headers, None).await
}
async fn user_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    user_form(state, headers, Some(id)).await
}
async fn user_form(
    state: AppState,
    headers: HeaderMap,
    id: Option<i64>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, "/users", true)?;
        let user = match id {
            Some(id) => Some(db::user(db, id)?.ok_or_else(AppError::missing)?),
            None => None,
        };
        if user.as_ref().is_some_and(|u| u.role_id == 1) && who.user.role_id != 1 {
            return Err(AppError::forbidden());
        }
        let roles = db::roles(db)?
            .into_iter()
            .filter(|r| who.user.role_id == 1 || r.id != 1)
            .collect();
        Ok(html(
            who,
            "/users",
            Page::UserForm(user, roles, crate::organization::options(db)?),
            None,
        ))
    })
    .await
}

async fn user_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<UserForm>,
) -> Result<Response, AppError> {
    work(state,move |db| {
        let who = require(db,&headers,"/users",true)?;
        csrf(&who,&form.csrf)?;
        db.query_one("SELECT pg_advisory_xact_lock(hashtext(current_schema() || '.users')::bigint)",&[])?;
        let name = text(&form.name,2,100,"Nama")?;
        let email = email(&form.email)?;
        let division = crate::organization::selection(db, "divisions", form.division_id)?;
        let job_title = crate::organization::selection(db, "job_titles", form.job_title_id)?;
        let active = form.active=="on";
        let previous = if form.id!=0 { Some(db::user(db,form.id)?.ok_or_else(AppError::missing)?) } else { None };
        if (form.role_id==1 || previous.as_ref().is_some_and(|u|u.role_id==1)) && who.user.role_id!=1 { return Err(AppError::forbidden()); }
        if form.id==who.user.id && (!active || form.role_id!=who.user.role_id) { return Err(AppError::invalid("Kamu tidak dapat menonaktifkan akun atau mengganti role milik sendiri.")); }
        let duplicate: bool = db.query_one("SELECT EXISTS(SELECT 1 FROM users WHERE lower(email)=$1 AND id<>$2)",&[&email,&form.id])?.get(0);
        if duplicate { return Err(AppError::invalid("Email tersebut sudah digunakan oleh akun lain.")); }
        if !db::roles(db)?.iter().any(|r|r.id==form.role_id) { return Err(AppError::invalid("Role yang dipilih tidak ditemukan.")); }
        if previous.as_ref().is_some_and(|old| old.role_id==1 && old.active && (form.role_id!=1 || !active)) {
            protect_last_admin(db)?;
        }
        let hash = if !form.password.is_empty() || form.id==0 {
            password(&form.password)?;
            Some(auth::hash_password(&form.password).map_err(|e|AppError::invalid(&e))?)
        } else { None };
        let mut tx = db.transaction()?;
        if form.id==0 {
            tx.execute("INSERT INTO users(name,email,password_hash,role_id,active,division_id,job_title_id) VALUES($1,$2,$3,$4,$5,$6,$7)",&[&name,&email,&hash,&form.role_id,&active,&division,&job_title])?;
        } else {
            tx.execute("UPDATE users SET name=$1,email=$2,role_id=$3,active=$4,password_hash=COALESCE($5,password_hash),division_id=CASE WHEN $6 THEN $7 ELSE division_id END,job_title_id=CASE WHEN $8 THEN $9 ELSE job_title_id END,division=CASE WHEN $7::bigint IS NOT NULL THEN '' ELSE division END,job_title=CASE WHEN $9::bigint IS NOT NULL THEN '' ELSE job_title END WHERE id=$10",&[&name,&email,&form.role_id,&active,&hash,&form.division_id.is_some(),&division,&form.job_title_id.is_some(),&job_title,&form.id])?;
            if hash.is_some() || !active || previous.as_ref().is_some_and(|u|u.role_id!=form.role_id) {
                tx.execute("DELETE FROM sessions WHERE user_id=$1",&[&form.id])?;
            }
        }
        tx.commit()?;
        Ok(saved("/users"))
    }).await
}

fn protect_last_admin(db: &mut impl GenericClient) -> Result<(), AppError> {
    let count: i64 = db
        .query_one(
            "SELECT COUNT(*) FROM users WHERE role_id=1 AND active=true",
            &[],
        )?
        .get(0);
    if count <= 1 {
        Err(AppError::invalid(
            "Minimal satu Super Admin aktif harus tetap tersedia.",
        ))
    } else {
        Ok(())
    }
}

async fn user_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<DeleteForm>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, "/users", true)?;
        csrf(&who, &form.csrf)?;
        db.query_one(
            "SELECT pg_advisory_xact_lock(hashtext(current_schema() || '.users')::bigint)",
            &[],
        )?;
        let target = db::user(db, form.id)?.ok_or_else(AppError::missing)?;
        if target.id == who.user.id {
            return Err(AppError::invalid(
                "Kamu tidak dapat menghapus akun milik sendiri.",
            ));
        }
        if target.role_id == 1 {
            if who.user.role_id != 1 {
                return Err(AppError::forbidden());
            }
            if target.active {
                protect_last_admin(db)?;
            }
        }
        db.execute("DELETE FROM users WHERE id=$1", &[&form.id])?;
        Ok(saved("/users"))
    })
    .await
}

async fn roles_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, "/roles", false)?;
        Ok(html(
            who,
            "/roles",
            Page::Roles(db::roles(db)?),
            query.notice,
        ))
    })
    .await
}
async fn role_new(State(state): State<AppState>, headers: HeaderMap) -> Result<Response, AppError> {
    role_form(state, headers, None).await
}
async fn role_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    role_form(state, headers, Some(id)).await
}
async fn role_form(
    state: AppState,
    headers: HeaderMap,
    id: Option<i64>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, "/roles", true)?;
        if id == Some(1) {
            return Err(AppError::invalid(
                "Super Admin adalah role sistem dan tidak dapat diubah.",
            ));
        }
        let role = match id {
            Some(id) => Some(
                db::roles(db)?
                    .into_iter()
                    .find(|r| r.id == id)
                    .ok_or_else(AppError::missing)?,
            ),
            None => None,
        };
        Ok(html(who, "/roles", Page::RoleForm(role), None))
    })
    .await
}
async fn role_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<RoleForm>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, "/roles", true)?;
        csrf(&who, &form.csrf)?;
        if form.id == 1 {
            return Err(AppError::invalid("Role sistem tidak dapat diubah."));
        }
        let name = text(&form.name, 2, 60, "Nama role")?;
        let description = text(&form.description, 0, 240, "Deskripsi")?;
        let duplicate: bool = db
            .query_one(
                "SELECT EXISTS(SELECT 1 FROM roles WHERE lower(name)=lower($1) AND id<>$2)",
                &[&name, &form.id],
            )?
            .get(0);
        if duplicate {
            return Err(AppError::invalid("Nama role sudah digunakan."));
        }
        if form.id == 0 {
            let id: i64 = db
                .query_one(
                    "INSERT INTO roles(name,description) VALUES($1,$2) RETURNING id",
                    &[&name, &description],
                )?
                .get(0);
            return Ok(
                Redirect::to(&format!("/roles/{}/permissions?notice=role_created", id))
                    .into_response(),
            );
        }
        if db.execute(
            "UPDATE roles SET name=$1,description=$2 WHERE id=$3",
            &[&name, &description, &form.id],
        )? == 0
        {
            return Err(AppError::missing());
        }
        Ok(saved("/roles"))
    })
    .await
}

async fn role_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<DeleteForm>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, "/roles", true)?;
        csrf(&who, &form.csrf)?;
        if form.id == 1 || form.id == who.user.role_id {
            return Err(AppError::invalid(
                "Role sistem atau role yang sedang kamu gunakan tidak dapat dihapus.",
            ));
        }
        let role = db::roles(db)?
            .into_iter()
            .find(|r| r.id == form.id)
            .ok_or_else(AppError::missing)?;
        if role.users > 0 {
            return Err(AppError::invalid(
                "Role masih digunakan oleh user. Pindahkan user ke role lain terlebih dahulu.",
            ));
        }
        db.execute("DELETE FROM roles WHERE id=$1", &[&form.id])?;
        Ok(saved("/roles"))
    })
    .await
}

async fn permissions_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, "/roles", false)?;
        let role = db::roles(db)?
            .into_iter()
            .find(|r| r.id == id)
            .ok_or_else(AppError::missing)?;
        let permissions = db::permissions(db, id)?;
        Ok(html(
            who,
            "/roles",
            Page::Permissions(role, permissions),
            query.notice,
        ))
    })
    .await
}

async fn permissions_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Form(fields): Form<HashMap<String, String>>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db,&headers,"/roles",true)?;
        csrf(&who,fields.get("csrf").map(String::as_str).unwrap_or_default())?;
        if id==1 { return Err(AppError::invalid("Hak Super Admin selalu penuh dan tidak dapat diubah.")); }
        if !db::roles(db)?.iter().any(|role| role.id == id) { return Err(AppError::missing()); }
        let menus = db::menus(db)?;
        for menu in menus {
            let show = fields.get(&format!("show_{}",menu.id)).is_some_and(|v|v=="on");
            let read = fields.get(&format!("read_{}",menu.id)).is_some_and(|v|v=="on");
            let edit = fields.get(&format!("edit_{}",menu.id)).is_some_and(|v|v=="on");
            if (edit || show) && !read { return Err(AppError::invalid("Izin Tampil dan Edit memerlukan izin Baca pada menu yang sama.")); }
            db.execute("INSERT INTO permissions(role_id,menu_id,can_show,can_read,can_edit) VALUES($1,$2,$3,$4,$5)
                ON CONFLICT(role_id,menu_id) DO UPDATE SET can_show=excluded.can_show,can_read=excluded.can_read,can_edit=excluded.can_edit",&[&id,&menu.id,&show,&read,&edit])?;
        }
        Ok(saved(&format!("/roles/{id}/permissions")))
    }).await
}

async fn menus_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, "/menus", false)?;
        Ok(html(
            who,
            "/menus",
            Page::Menus(db::menus(db)?),
            query.notice,
        ))
    })
    .await
}
async fn menu_new(State(state): State<AppState>, headers: HeaderMap) -> Result<Response, AppError> {
    menu_form(state, headers, None).await
}
async fn menu_edit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Response, AppError> {
    menu_form(state, headers, Some(id)).await
}
async fn menu_form(
    state: AppState,
    headers: HeaderMap,
    id: Option<i64>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, "/menus", true)?;
        let menu = match id {
            Some(id) => Some(
                db::menus(db)?
                    .into_iter()
                    .find(|m| m.id == id)
                    .ok_or_else(AppError::missing)?,
            ),
            None => None,
        };
        Ok(html(who, "/menus", Page::MenuForm(menu), None))
    })
    .await
}
async fn menu_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<MenuForm>,
) -> Result<Response, AppError> {
    work(state,move |db| {
        let who = require(db,&headers,"/menus",true)?;
        csrf(&who,&form.csrf)?;
        let name = text(&form.name,2,60,"Nama menu")?;
        let section = text(&form.section,2,40,"Grup menu")?;
        if !(0..=9999).contains(&form.position) { return Err(AppError::invalid("Urutan menu harus antara 0 dan 9999.")); }
        let old = if form.id!=0 { Some(db::menus(db)?.into_iter().find(|m|m.id==form.id).ok_or_else(AppError::missing)?) } else {None};
        let path = form.path.trim();
        let system = old.as_ref().is_some_and(|m|m.system);
        if system && old.as_ref().is_some_and(|m|m.path!=path) { return Err(AppError::invalid("Alamat menu sistem tidak dapat diubah.")); }
        if !system && !valid_workspace_path(path) { return Err(AppError::invalid("Alamat menu baru harus /workspace/nama-menu. Gunakan huruf kecil, angka, atau tanda hubung.")); }
        let duplicate: bool = db.query_one("SELECT EXISTS(SELECT 1 FROM menus WHERE path=$1 AND id<>$2)",&[&path,&form.id])?.get(0);
        if duplicate { return Err(AppError::invalid("Alamat menu sudah digunakan.")); }
        if system && form.active!="on" { return Err(AppError::invalid("Menu sistem harus tetap aktif. Gunakan pengaturan role untuk menyembunyikannya.")); }
        let active = form.active=="on";
        if form.id==0 {
            db.execute("INSERT INTO menus(name,path,section,position,active) VALUES($1,$2,$3,$4,$5)",&[&name,&path,&section,&form.position,&active])?;
        } else {
            db.execute("UPDATE menus SET name=$1,path=$2,section=$3,position=$4,active=$5 WHERE id=$6",&[&name,&path,&section,&form.position,&active,&form.id])?;
        }
        Ok(saved("/menus"))
    }).await
}

fn valid_workspace_path(path: &str) -> bool {
    path.strip_prefix("/workspace/").is_some_and(|slug| {
        !slug.is_empty()
            && slug.len() <= 60
            && slug
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    })
}

async fn menu_delete(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<DeleteForm>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = require(db, &headers, "/menus", true)?;
        csrf(&who, &form.csrf)?;
        let menu = db::menus(db)?
            .into_iter()
            .find(|m| m.id == form.id)
            .ok_or_else(AppError::missing)?;
        if menu.system {
            return Err(AppError::invalid("Menu sistem tidak dapat dihapus."));
        }
        db.execute("DELETE FROM menus WHERE id=$1", &[&form.id])?;
        Ok(saved("/menus"))
    })
    .await
}

async fn profile_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PageQuery>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let who = signed_in(db, &headers)?;
        let local_password: bool = db
            .query_one(
                "SELECT password_hash IS NOT NULL FROM users WHERE id=$1",
                &[&who.user.id],
            )?
            .get(0);
        Ok(html(
            who,
            "/profile",
            Page::Profile(local_password),
            query.notice,
        ))
    })
    .await
}
async fn password_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(form): Form<PasswordForm>,
) -> Result<Response, AppError> {
    let secure = state.secure_cookie;
    work(state, move |db| {
        let who = signed_in(db, &headers)?;
        csrf(&who, &form.csrf)?;
        password(&form.password)?;
        if form.password != form.confirm {
            return Err(AppError::invalid("Konfirmasi password belum sama."));
        }
        let old: Option<String> = db
            .query_one(
                "SELECT password_hash FROM users WHERE id=$1",
                &[&who.user.id],
            )?
            .get(0);
        if !old.is_some_and(|old| auth::verify_password(&form.current_password, &old)) {
            return Err(AppError::invalid("Password saat ini belum benar."));
        }
        let hash = auth::hash_password(&form.password).map_err(|e| AppError::invalid(&e))?;
        let mut tx = db.transaction()?;
        tx.execute(
            "UPDATE users SET password_hash=$1 WHERE id=$2",
            &[&hash, &who.user.id],
        )?;
        tx.execute("DELETE FROM sessions WHERE user_id=$1", &[&who.user.id])?;
        let (token, _) = auth::new_session(&mut tx, Some(who.user.id))?;
        tx.commit()?;
        let mut response = saved("/profile");
        response.headers_mut().insert(
            header::SET_COOKIE,
            auth::cookie(&token, secure).parse().unwrap(),
        );
        Ok(response)
    })
    .await
}

async fn workspace_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(slug): Path<String>,
) -> Result<Response, AppError> {
    work(state, move |db| {
        let path = format!("/workspace/{slug}");
        if !db::menus(db)?.iter().any(|m| m.path == path && m.active) {
            return Err(AppError::missing());
        }
        let who = require(db, &headers, &path, false)?;
        let name = who
            .permissions
            .iter()
            .find(|p| p.menu.path == path)
            .map(|p| p.menu.name.clone())
            .unwrap_or_default();
        Ok(html(who, &path, Page::Workspace(name), None))
    })
    .await
}
