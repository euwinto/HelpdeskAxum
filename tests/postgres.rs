use axum::http::{HeaderMap, header};
use helpdesk::{auth, config, db};

struct TestSchema {
    pool: config::Pool,
    name: String,
}

impl Drop for TestSchema {
    fn drop(&mut self) {
        // Only this test's fresh UUID-named schema can be removed by the guard.
        if self.name.starts_with("test_helpdesk_db_")
            && self.name.len() == 49
            && self.name[17..].bytes().all(|b| b.is_ascii_hexdigit())
            && let Ok(mut client) = self.pool.get()
        {
            let _ =
                client.batch_execute(&format!("DROP SCHEMA IF EXISTS \"{}\" CASCADE", self.name));
        }
    }
}

#[test]
#[ignore = "requires development PostgreSQL from .env; uses and removes a fresh isolated schema"]
fn postgres_persistence_sessions_and_constraints() {
    dotenvy::dotenv().ok();
    let pool = config::pool().unwrap();
    let name = format!("test_helpdesk_db_{}", uuid::Uuid::new_v4().simple());
    let schema = TestSchema {
        pool: pool.clone(),
        name,
    };
    let mut client = pool.get().unwrap();
    client
        .batch_execute(&format!(
            "CREATE SCHEMA \"{}\"; SET search_path TO \"{}\",pg_catalog",
            schema.name, schema.name
        ))
        .unwrap();
    client
        .batch_execute(include_str!("../migrations/001_initial.sql"))
        .unwrap();
    let hash = auth::hash_password("Database-test-password!42").unwrap();
    client
        .execute(
            "INSERT INTO roles(id,name,description) VALUES(1,'Super Admin',''),(2,'Reader','')",
            &[],
        )
        .unwrap();
    client.execute("INSERT INTO users(id,name,email,password_hash,role_id) VALUES(1,'Test administrator','db-admin@example.test',$1,1)",&[&hash]).unwrap();
    client.execute("INSERT INTO menus(id,name,path,section,position,active,system) VALUES(1,'Users','/users','Admin',10,true,true)",&[]).unwrap();
    client
        .batch_execute("SELECT setval('menus_id_seq',1)")
        .unwrap();
    client
        .batch_execute(include_str!("../migrations/013_organization_masters.sql"))
        .unwrap();
    assert!(!db::permissions(&mut *client, 2).unwrap()[0].read);
    assert!(
        client
            .execute("INSERT INTO permissions VALUES(2,1,true,false,true)", &[])
            .is_err()
    );
    client
        .execute("INSERT INTO permissions VALUES(2,1,false,true,false)", &[])
        .unwrap();
    assert!(db::permissions(&mut *client, 2).unwrap()[0].read);
    assert!(!db::permissions(&mut *client, 2).unwrap()[0].show);
    let (token, csrf) = auth::new_session(&mut *client, Some(1)).unwrap();
    let mut headers = HeaderMap::new();
    headers.insert(
        header::COOKIE,
        format!("helpdesk_session={token}").parse().unwrap(),
    );
    assert_eq!(
        auth::identity(&mut *client, &headers)
            .unwrap()
            .unwrap()
            .csrf,
        csrf
    );
    let stored: String = client
        .query_one("SELECT token_hash FROM sessions", &[])
        .unwrap()
        .get(0);
    assert_ne!(stored, token);
    client
        .execute("UPDATE users SET active=false WHERE id=1", &[])
        .unwrap();
    assert!(auth::identity(&mut *client, &headers).unwrap().is_none());
    client
        .execute("UPDATE users SET active=true WHERE id=1", &[])
        .unwrap();
    client
        .execute("UPDATE sessions SET expires_at=0", &[])
        .unwrap();
    assert!(auth::session(&mut *client, &headers).unwrap().is_none());
    client.execute("INSERT INTO users(id,name,email,password_hash,role_id) VALUES(2,'Reader','reader@example.test',$1,2)",&[&hash]).unwrap();
    assert!(client.execute("DELETE FROM roles WHERE id=2", &[]).is_err());
    client.execute("DELETE FROM menus WHERE id=1", &[]).unwrap();
    assert!(
        db::permissions(&mut *client, 2)
            .unwrap()
            .iter()
            .all(|p| !p.read)
    );
    drop(client);
    db::initialize(&pool, &schema.name).unwrap();
    let mut reopened = pool.get().unwrap();
    reopened
        .batch_execute(&format!(
            "SET search_path TO \"{}\",pg_catalog",
            schema.name
        ))
        .unwrap();
    let users = db::users(&mut *reopened).unwrap();
    assert_eq!(users.len(), 2);
    assert_eq!(users[0].email, "db-admin@example.test");
    let stored: String = reopened
        .query_one("SELECT password_hash FROM users WHERE id=1", &[])
        .unwrap()
        .get(0);
    assert_eq!(stored, hash);
    reopened
        .batch_execute(include_str!("../migrations/004_helpdesk_records.sql"))
        .unwrap();
    reopened
        .batch_execute(include_str!("../migrations/004_helpdesk_records.sql"))
        .unwrap();
    let application: i64 = reopened
        .query_one(
            "INSERT INTO applications(code,name) VALUES('WMS','Warehouse') RETURNING id",
            &[],
        )
        .unwrap()
        .get(0);
    assert!(
        reopened
            .execute(
                "INSERT INTO applications(code,name) VALUES('WMS','Duplicate')",
                &[]
            )
            .is_err()
    );
    assert!(
        reopened
            .execute(
                "INSERT INTO applications(code,name) VALUES('bad code','Invalid')",
                &[]
            )
            .is_err()
    );
    let note = "Login gagal\nKode 403";
    let record: i64 = reopened.query_one("INSERT INTO ts_helpdesk(application_id,trouble,created_by,updated_by) VALUES($1,$2,1,1) RETURNING id", &[&application,&note]).unwrap().get(0);
    assert!(
        reopened
            .execute("DELETE FROM applications WHERE id=$1", &[&application])
            .is_err()
    );
    let row = reopened
        .query_one(
            "SELECT trouble,troubleshooting FROM ts_helpdesk WHERE id=$1",
            &[&record],
        )
        .unwrap();
    assert_eq!(row.get::<_, String>(0), note);
    assert_eq!(row.get::<_, String>(1), "");
    reopened
        .execute("DELETE FROM ts_helpdesk WHERE id=$1", &[&record])
        .unwrap();
    assert_eq!(
        reopened
            .execute("DELETE FROM applications WHERE id=$1", &[&application])
            .unwrap(),
        1
    );
    reopened
        .batch_execute(include_str!("../migrations/005_knowledge.sql"))
        .unwrap();
    reopened
        .batch_execute(include_str!("../migrations/005_knowledge.sql"))
        .unwrap();
    let app: i64 = reopened
        .query_one(
            "INSERT INTO applications(code,name) VALUES('KNOW','Knowledge test') RETURNING id",
            &[],
        )
        .unwrap()
        .get(0);
    let id:i64=reopened.query_one("INSERT INTO knowledge(application_id,title,content,created_by,updated_by) VALUES($1,'Panduan','**Penting**',1,2) RETURNING id",&[&app]).unwrap().get(0);
    assert!(
        reopened
            .execute("DELETE FROM applications WHERE id=$1", &[&app])
            .is_err()
    );
    assert!(
        reopened
            .execute(
                "INSERT INTO knowledge(application_id,title,content) VALUES($1,'','empty title')",
                &[&app]
            )
            .is_err()
    );
    assert!(
        reopened
            .execute(
                "INSERT INTO knowledge(application_id,title,content) VALUES($1,'Title',$2)",
                &[&app, &"x".repeat(100001)]
            )
            .is_err()
    );
    assert_eq!(
        helpdesk::records::applications(&mut *reopened)
            .unwrap()
            .iter()
            .find(|a| a.id == app)
            .unwrap()
            .records,
        1
    );
    let entry = reopened
        .query_one(
            "SELECT created_by,updated_by,created_at=updated_at FROM knowledge WHERE id=$1",
            &[&id],
        )
        .unwrap();
    assert_eq!(entry.get::<_, i64>(0), 1);
    assert_eq!(entry.get::<_, i64>(1), 2);
    assert!(entry.get::<_, bool>(2));
    reopened
        .batch_execute(include_str!("../migrations/006_ticket_workflow.sql"))
        .unwrap();
    reopened
        .batch_execute(include_str!("../migrations/006_ticket_workflow.sql"))
        .unwrap();
    let workflow:i64=reopened.query_one("INSERT INTO tickets(application_id,kind,title,description,requester_id,requester_name) VALUES($1,'complaint','Keluhan uji','Rincian',1,'Pemohon snapshot') RETURNING id",&[&app]).unwrap().get(0);
    assert!(
        reopened
            .execute("DELETE FROM applications WHERE id=$1", &[&app])
            .is_err()
    );
    assert!(
        reopened
            .execute(
                "UPDATE tickets SET status='unknown' WHERE id=$1",
                &[&workflow]
            )
            .is_err()
    );
    assert!(
        reopened
            .execute(
                "UPDATE tickets SET status='resolved' WHERE id=$1",
                &[&workflow]
            )
            .is_err()
    );
    reopened.execute("INSERT INTO ticket_events(ticket_id,actor_id,actor_name,to_status,note) VALUES($1,1,'Admin snapshot','pending_spv','Pengajuan')",&[&workflow]).unwrap();
    assert!(
        reopened
            .execute("DELETE FROM tickets WHERE id=$1", &[&workflow])
            .is_err()
    );
    let seeded: i64 = reopened
        .query_one(
            "SELECT COUNT(*) FROM roles WHERE name IN ('SPV','Manajer','Pemohon Helpdesk')",
            &[],
        )
        .unwrap()
        .get(0);
    assert_eq!(seeded, 3);
    let spv:bool=reopened.query_one("SELECT p.can_edit FROM permissions p JOIN roles r ON r.id=p.role_id JOIN menus m ON m.id=p.menu_id WHERE r.name='SPV' AND m.path='/approvals/spv'",&[]).unwrap().get(0);
    assert!(spv);
}
