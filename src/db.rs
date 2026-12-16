use crate::{config, models::*};
use postgres::{GenericClient, Row};

#[derive(Clone)]
pub struct AppState {
    pub pool: config::Pool,
    pub schema: String,
    pub secure_cookie: bool,
}

pub fn initialize(pool: &config::Pool, schema: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut client = pool.get()?;
    let mut tx = client.transaction()?;
    tx.query_one(
        "SELECT pg_advisory_xact_lock(hashtext($1)::bigint)",
        &[&format!("{schema}.bootstrap")],
    )?;
    tx.batch_execute(&format!("CREATE SCHEMA IF NOT EXISTS \"{schema}\"; SET LOCAL search_path TO \"{schema}\", pg_catalog;"))?;
    let has_sso_tables: bool = tx
        .query_one(
            "SELECT EXISTS (
                SELECT 1 FROM pg_catalog.pg_tables
                WHERE schemaname = $1 AND tablename IN (
                    'external_identities', 'oidc_login_requests', 'sso_role_mappings',
                    'sso_session_permissions', 'keycloak_menu_sync', 'keycloak_role_creation'
                )
            )",
            &[&schema],
        )?
        .get(0);
    if has_sso_tables {
        return Err(format!(
            "Schema {schema} masih berisi tabel SSO. Gunakan schema terpisah atau jalankan sql/11_remove_sso.sql pada schema khusus proyek login lokal."
        )
        .into());
    }
    tx.batch_execute(include_str!("../migrations/001_initial.sql"))?;
    tx.batch_execute(include_str!("../migrations/012_user_organization.sql"))?;
    let exists: bool = tx
        .query_one("SELECT EXISTS(SELECT 1 FROM users)", &[])?
        .get(0);
    if !exists {
        let email = std::env::var("ADMIN_EMAIL")
            .unwrap_or_else(|_| "admin@helpdesk.local".into())
            .trim()
            .to_lowercase();
        let supplied = std::env::var("ADMIN_PASSWORD").ok();
        let password = supplied
            .clone()
            .unwrap_or_else(|| format!("Hd!{}", uuid::Uuid::new_v4().simple()));
        if password.len() < 12 || password.len() > 128 {
            return Err("ADMIN_PASSWORD harus sepanjang 12 sampai 128 byte.".into());
        }
        let hash = crate::auth::hash_password(&password).map_err(std::io::Error::other)?;
        if supplied.is_none() {
            std::fs::create_dir_all(".local")?;
            std::fs::write(
                ".local/bootstrap-postgres-admin.txt",
                format!(
                    "Email: {email}\nPassword: {password}\n\nGanti password lewat Profil setelah login, lalu hapus file ini.\n"
                ),
            )?;
        }
        tx.batch_execute(include_str!("../migrations/002_seed.sql"))?;
        tx.execute(
            "INSERT INTO users(name,email,password_hash,role_id) VALUES('Administrator',$1,$2,1)",
            &[&email, &hash],
        )?;
        if supplied.is_none() {
            println!("Akun awal tersimpan di .local/bootstrap-postgres-admin.txt");
        }
    }
    tx.batch_execute(include_str!("../migrations/013_organization_masters.sql"))?;
    if !tx
        .query_one(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version=16)",
            &[],
        )?
        .get::<_, bool>(0)
    {
        tx.batch_execute(include_str!("../migrations/016_approval_role_names.sql"))?;
    }
    if crate::tickets::installed(&mut tx)? {
        crate::tickets::apply_division_schema(&mut tx)?;
    } else {
        tx.batch_execute(
            "ALTER TABLE IF EXISTS ts_helpdesk ADD COLUMN IF NOT EXISTS ticket_id BIGINT",
        )?;
    }
    tx.commit()?;
    Ok(())
}

pub fn users(db: &mut impl GenericClient) -> Result<Vec<User>, postgres::Error> {
    Ok(db.query("SELECT u.id,u.name,u.email,u.role_id,r.name,u.active,COALESCE(d.name,u.division),COALESCE(j.name,u.job_title),u.division_id,u.job_title_id,j.code,d.code FROM users u JOIN roles r ON r.id=u.role_id LEFT JOIN divisions d ON d.id=u.division_id LEFT JOIN job_titles j ON j.id=u.job_title_id ORDER BY u.id",&[])?.iter().map(user_row).collect())
}

pub fn user(db: &mut impl GenericClient, id: i64) -> Result<Option<User>, postgres::Error> {
    Ok(db.query_opt("SELECT u.id,u.name,u.email,u.role_id,r.name,u.active,COALESCE(d.name,u.division),COALESCE(j.name,u.job_title),u.division_id,u.job_title_id,j.code,d.code FROM users u JOIN roles r ON r.id=u.role_id LEFT JOIN divisions d ON d.id=u.division_id LEFT JOIN job_titles j ON j.id=u.job_title_id WHERE u.id=$1",&[&id])?.as_ref().map(user_row))
}

fn user_row(r: &Row) -> User {
    User {
        id: r.get(0),
        name: r.get(1),
        email: r.get(2),
        role_id: r.get(3),
        role_name: r.get(4),
        active: r.get(5),
        division: r.get(6),
        job_title: r.get(7),
        division_id: r.get(8),
        job_title_id: r.get(9),
        job_code: r.get(10),
        division_code: r.get(11),
    }
}

pub fn roles(db: &mut impl GenericClient) -> Result<Vec<Role>, postgres::Error> {
    Ok(db.query("SELECT r.id,r.name,r.description,COUNT(u.id) FROM roles r LEFT JOIN users u ON u.role_id=r.id GROUP BY r.id ORDER BY r.id",&[])?.iter().map(|r|Role{id:r.get(0),name:r.get(1),description:r.get(2),users:r.get(3)}).collect())
}

pub fn menus(db: &mut impl GenericClient) -> Result<Vec<Menu>, postgres::Error> {
    Ok(db
        .query(
            "SELECT id,name,path,section,position,active,system FROM menus ORDER BY position,id",
            &[],
        )?
        .iter()
        .map(menu_row)
        .collect())
}

fn menu_row(r: &Row) -> Menu {
    Menu {
        id: r.get(0),
        name: r.get(1),
        path: r.get(2),
        section: r.get(3),
        position: r.get(4),
        active: r.get(5),
        system: r.get(6),
    }
}

pub fn permissions(
    db: &mut impl GenericClient,
    role: i64,
) -> Result<Vec<Permission>, postgres::Error> {
    Ok(db.query("SELECT m.id,m.name,m.path,m.section,m.position,m.active,m.system,
        CASE WHEN $1::bigint=1 THEN true ELSE COALESCE(p.can_show,false) END,
        CASE WHEN $1::bigint=1 THEN true ELSE COALESCE(p.can_read,false) END,
        CASE WHEN $1::bigint=1 THEN true ELSE COALESCE(p.can_edit,false) END
        FROM menus m LEFT JOIN permissions p ON p.menu_id=m.id AND p.role_id=$1 ORDER BY m.position,m.id",&[&role])?.iter().map(|r|Permission{menu:menu_row(r),show:r.get(7),read:r.get(8),edit:r.get(9)}).collect())
}
