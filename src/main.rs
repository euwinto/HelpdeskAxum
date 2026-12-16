use helpdesk::{
    config,
    db::{self, AppState},
    handlers,
};

fn prepare() -> Result<AppState, Box<dyn std::error::Error + Send + Sync>> {
    let pool = config::pool().map_err(|e| e.to_string())?;
    let schema = config::schema().map_err(|e| e.to_string())?;
    db::initialize(&pool, &schema).map_err(|e| e.to_string())?;
    Ok(AppState {
        pool,
        schema,
        secure_cookie: std::env::var("COOKIE_SECURE").is_ok_and(|v| v == "true"),
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let argument = std::env::args().nth(1);
    if argument.as_deref() == Some("--check-db") {
        return config::inspect();
    }
    let state = prepare().map_err(|e| std::io::Error::other(e.to_string()))?;
    if argument.as_deref() == Some("--migrate-tickets") {
        helpdesk::tickets::apply_schema(&state.pool, &state.schema)?;
        println!("Schema tiket dan approval selesai disiapkan.");
        return Ok(());
    }
    if argument.as_deref() == Some("--migrate-knowledge") {
        helpdesk::knowledge::apply_schema(&state.pool, &state.schema)?;
        println!("Schema Knowledge selesai disiapkan.");
        return Ok(());
    }
    if argument.as_deref() == Some("--migrate-ts") {
        helpdesk::records::apply_schema(&state.pool, &state.schema)?;
        println!("Schema Master Aplikasi dan TS Helpdesk selesai disiapkan.");
        return Ok(());
    }
    if argument.as_deref() == Some("--migrate") {
        println!(
            "Migrasi dan bootstrap PostgreSQL selesai pada schema {}.",
            state.schema
        );
        return Ok(());
    }
    // The synchronous PostgreSQL clients must outlive Tokio and be dropped outside its runtime.
    let pool_guard = state.pool.clone();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let result = runtime.block_on(async {
        let addr = std::env::var("APP_ADDR").unwrap_or_else(|_| {
            let port = std::env::var("PORT").unwrap_or_else(|_| "3000".into());
            if std::env::var_os("PORT").is_some() {
                format!("0.0.0.0:{port}")
            } else {
                format!("127.0.0.1:{port}")
            }
        });
        let listener = tokio::net::TcpListener::bind(&addr).await?;
        println!("IT Helpdesk siap di http://{addr}");
        axum::serve(listener, handlers::router(state))
            .with_graceful_shutdown(async {
                let _ = tokio::signal::ctrl_c().await;
            })
            .await
    });
    drop(runtime);
    drop(pool_guard);
    result?;
    Ok(())
}
