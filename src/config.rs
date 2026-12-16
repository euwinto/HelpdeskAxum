use postgres::config::SslMode;
use postgres_native_tls::MakeTlsConnector;

pub type Manager = r2d2_postgres::PostgresConnectionManager<MakeTlsConnector>;
pub type Pool = r2d2::Pool<Manager>;

fn tls_settings(mode: &str, trust: &str) -> Result<(SslMode, bool), &'static str> {
    let trust_server = match trust {
        "true" => true,
        "false" => false,
        _ => return Err("PGSSL_TRUST_SERVER_CERTIFICATE harus true atau false."),
    };
    match (mode, trust_server) {
        ("disable", false) => Ok((SslMode::Disable, false)),
        ("require", trust) => Ok((SslMode::Require, trust)),
        ("verify-full", false) => Ok((SslMode::Require, false)),
        ("disable" | "verify-full", true) => {
            Err("Trust server certificate hanya dapat digunakan dengan PGSSLMODE=require.")
        }
        _ => Err("PGSSLMODE harus disable, require, atau verify-full."),
    }
}

pub fn schema() -> Result<String, Box<dyn std::error::Error>> {
    let schema = std::env::var("PGSCHEMA").unwrap_or_else(|_| "helpdesk".into());
    if schema.is_empty()
        || schema.len() > 63
        || !schema
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        || schema.starts_with(|c: char| c.is_ascii_digit())
        || schema.starts_with("pg_")
        || schema == "public"
    {
        return Err("PGSCHEMA harus berupa nama schema aplikasi tersendiri: huruf kecil, angka, atau underscore.".into());
    }
    Ok(schema)
}

fn manager(database_required: bool) -> Result<Manager, Box<dyn std::error::Error>> {
    let mut config = postgres::Config::new();
    config.host(&std::env::var("PGHOST").unwrap_or_else(|_| "127.0.0.1".into()));
    config.port(
        std::env::var("PGPORT")
            .unwrap_or_else(|_| "5432".into())
            .parse()?,
    );
    config.user(&std::env::var("PGUSER").unwrap_or_else(|_| "postgres".into()));
    if let Ok(password) = std::env::var("PGPASSWORD") {
        config.password(password);
    }
    let database = std::env::var("PGDATABASE").unwrap_or_default();
    if database.trim().is_empty() && database_required {
        return Err("PGDATABASE belum diisi. Tentukan database development di .env sebelum menjalankan migrasi/aplikasi.".into());
    }
    config.dbname(if database.trim().is_empty() {
        "postgres"
    } else {
        database.trim()
    });
    let mode = std::env::var("PGSSLMODE").unwrap_or_else(|_| "require".into());
    let trust = std::env::var("PGSSL_TRUST_SERVER_CERTIFICATE").unwrap_or_else(|_| "false".into());
    let (ssl_mode, trust_server) = tls_settings(&mode, &trust)?;
    config.ssl_mode(ssl_mode);
    config.application_name("it-helpdesk");
    config.connect_timeout(std::time::Duration::from_secs(5));
    let mut tls = native_tls::TlsConnector::builder();
    if trust_server {
        tls.danger_accept_invalid_certs(true);
        tls.danger_accept_invalid_hostnames(true);
        eprintln!(
            "PostgreSQL development: TLS aktif; Trust server certificate diaktifkan secara eksplisit."
        );
    }
    if let Ok(path) = std::env::var("PGSSLROOTCERT")
        && !path.trim().is_empty()
    {
        tls.add_root_certificate(native_tls::Certificate::from_pem(&std::fs::read(path)?)?);
    }
    let tls = MakeTlsConnector::new(tls.build()?);
    Ok(Manager::new(config, tls))
}

#[derive(Debug)]
struct PoolConnectionError;

impl r2d2::HandleError<postgres::Error> for PoolConnectionError {
    fn handle_error(&self, error: postgres::Error) {
        if let Some(db) = error.as_db_error() {
            eprintln!(
                "Koneksi pool PostgreSQL ditolak server (SQLSTATE {}).",
                db.code().code()
            );
        } else if let Some(source) = std::error::Error::source(&error) {
            eprintln!("Koneksi pool PostgreSQL gagal: {source}");
        } else {
            eprintln!("Koneksi pool PostgreSQL gagal: {error}");
        }
    }
}

pub fn pool() -> Result<Pool, Box<dyn std::error::Error>> {
    let timeout: u64 = std::env::var("PGPOOL_TIMEOUT_SECONDS")
        .unwrap_or_else(|_| "10".into())
        .parse()
        .map_err(|_| "PGPOOL_TIMEOUT_SECONDS harus angka antara 1 dan 300.")?;
    if !(1..=300).contains(&timeout) {
        return Err("PGPOOL_TIMEOUT_SECONDS harus antara 1 dan 300.".into());
    }
    Ok(r2d2::Pool::builder()
        .max_size(8)
        .error_handler(Box::new(PoolConnectionError))
        .min_idle(Some(1))
        .connection_timeout(std::time::Duration::from_secs(timeout))
        .build(manager(true)?)?)
}

pub fn inspect() -> Result<(), Box<dyn std::error::Error>> {
    use r2d2::ManageConnection;
    let mut client = manager(false)?.connect()?;
    let row = client.query_one("SELECT current_database(), current_user, version()", &[])?;
    println!(
        "Koneksi PostgreSQL berhasil. Database: {}; user: {}",
        row.get::<_, String>(0),
        row.get::<_, String>(1)
    );
    println!("{}", row.get::<_, String>(2));
    println!("Database development yang tersedia:");
    for row in client.query("SELECT datname FROM pg_database WHERE NOT datistemplate AND has_database_privilege(current_user,datname,'CONNECT') ORDER BY datname",&[])? {
        println!("  {}",row.get::<_,String>(0));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trusting_a_server_is_explicit_and_cannot_override_verify_full() {
        assert!(!tls_settings("require", "false").unwrap().1);
        assert!(tls_settings("require", "true").unwrap().1);
        assert!(!tls_settings("verify-full", "false").unwrap().1);
        assert!(tls_settings("verify-full", "true").is_err());
        assert!(tls_settings("disable", "true").is_err());
        assert!(tls_settings("require", "yes").is_err());
    }
}
