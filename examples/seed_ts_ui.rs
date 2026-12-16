fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let schema = helpdesk::config::schema()?;
    let suffix = schema
        .strip_prefix("test_helpdesk_")
        .ok_or("Fixture hanya boleh untuk schema tes browser.")?;
    if suffix.is_empty() || !suffix.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Schema fixture tidak valid.".into());
    }
    let pool = helpdesk::config::pool()?;
    let mut db = pool.get()?;
    let mut tx = db.transaction()?;
    tx.batch_execute(&format!("SET LOCAL search_path TO \"{schema}\",pg_catalog"))?;
    let app:i64 = tx.query_one("INSERT INTO applications(code,name) VALUES('UI-QA','Aplikasi uji tampilan') RETURNING id", &[])?.get(0);
    let erp: i64 = tx
        .query_one(
            "INSERT INTO applications(code,name) VALUES('UI-ERP','ERP uji tampilan') RETURNING id",
            &[],
        )?
        .get(0);
    for (trouble, solution, date) in [
        (
            "Sebelum periode lokal",
            "Sudah diperiksa",
            "2026-01-01T16:59:59+00:00",
        ),
        (
            "Awal hari lokal",
            "Restart layanan dan verifikasi koneksi berhasil.",
            "2026-01-01T17:00:00+00:00",
        ),
        ("Akhir hari lokal", "", "2026-01-02T16:59:59+00:00"),
        ("Setelah periode lokal", "", "2026-01-02T17:00:00+00:00"),
    ] {
        tx.execute("INSERT INTO ts_helpdesk(application_id,trouble,troubleshooting,created_by,updated_by,created_at,updated_at) VALUES($1,$2,$3,1,1,$4::text::timestamptz,$4::text::timestamptz)", &[&app,&trouble,&solution,&date])?;
    }
    tx.execute("INSERT INTO ts_helpdesk(application_id,trouble,troubleshooting,created_by,updated_by,created_at,updated_at) VALUES($1,'ERP terfilter','Selesai diperiksa',1,1,'2026-01-02T08:00:00+00:00','2026-01-02T08:00:00+00:00')", &[&erp])?;
    let password = helpdesk::auth::hash_password("Ts-ui-readonly!42")?;
    let reader:i64 = tx.query_one("INSERT INTO users(name,email,password_hash,role_id) VALUES('Pembaca UI','ts-ui-reader@example.test',$1,3) RETURNING id", &[&password])?.get(0);
    tx.execute("INSERT INTO permissions(role_id,menu_id,can_show,can_read,can_edit) SELECT 3,id,true,true,false FROM menus WHERE path='/ts-helpdesk' ON CONFLICT(role_id,menu_id) DO UPDATE SET can_show=true,can_read=true,can_edit=false", &[])?;
    for (title, status, requester) in [
        ("Tiket siap milik Anda", "approved", reader),
        ("Tiket siap tim", "approved", 1),
        ("Tiket sedang ditangani", "in_progress", 1),
        ("Belum disetujui manajer", "pending_manager", 1),
    ] {
        tx.execute("INSERT INTO tickets(application_id,kind,title,description,status,requester_id,requester_name,created_at,updated_at) VALUES($1,'request',$2,'Fixture tampilan TS',$3,$4,'Pemohon uji','2026-01-02T03:00:00+00:00','2026-01-02T03:00:00+00:00')", &[&app,&title,&status,&requester])?;
    }
    for (title, date, requester) in [
        ("Selesai pagi", "2026-01-02T03:00:00+00:00", 1),
        ("Selesai paling baru", "2026-01-02T13:00:00+00:00", reader),
        ("Selesai di luar periode", "2026-01-03T03:00:00+00:00", 1),
    ] {
        tx.execute("INSERT INTO tickets(application_id,kind,title,description,status,requester_id,requester_name,resolution,resolved_by,resolved_name,resolved_at,created_at,updated_at) VALUES($1,'request',$2,'Fixture riwayat TS','resolved',$3,'Pemohon uji','Perbaikan dan verifikasi berhasil',1,'Administrator',$4::text::timestamptz,'2025-12-01T03:00:00+00:00',$4::text::timestamptz)", &[&app,&title,&requester,&date])?;
    }
    tx.commit()?;
    println!("Fixture UI TS dibuat pada schema tes terpisah.");
    Ok(())
}
