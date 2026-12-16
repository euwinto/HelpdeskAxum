-- IT Helpdesk: fondasi master user, role, menu, izin dan sesi.
-- Jalankan seluruh script ini dari koneksi ke database "Helpdesk".
-- Tidak menghapus tabel atau data yang sudah ada.
-- Role dan menu awal dibuat; akun admin dibuat oleh bootstrap aplikasi.
BEGIN;
CREATE SCHEMA IF NOT EXISTS helpdesk;
SET LOCAL search_path TO helpdesk, pg_catalog;

CREATE TABLE IF NOT EXISTS schema_migrations (
    version BIGINT PRIMARY KEY,
    applied_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS roles (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT ''
);
CREATE UNIQUE INDEX IF NOT EXISTS roles_name_unique ON roles(lower(name));
CREATE TABLE IF NOT EXISTS users (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    email TEXT NOT NULL,
    division VARCHAR(100) NOT NULL DEFAULT '',
    job_title VARCHAR(100) NOT NULL DEFAULT '',
    password_hash TEXT,
    role_id BIGINT NOT NULL REFERENCES roles(id) ON DELETE RESTRICT,
    active BOOLEAN NOT NULL DEFAULT true
);
CREATE UNIQUE INDEX IF NOT EXISTS users_email_unique ON users(lower(email));
CREATE TABLE IF NOT EXISTS menus (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL,
    path TEXT NOT NULL UNIQUE,
    section TEXT NOT NULL,
    position BIGINT NOT NULL DEFAULT 0,
    active BOOLEAN NOT NULL DEFAULT true,
    system BOOLEAN NOT NULL DEFAULT false
);
CREATE TABLE IF NOT EXISTS permissions (
    role_id BIGINT NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    menu_id BIGINT NOT NULL REFERENCES menus(id) ON DELETE CASCADE,
    can_show BOOLEAN NOT NULL DEFAULT false,
    can_read BOOLEAN NOT NULL DEFAULT false,
    can_edit BOOLEAN NOT NULL DEFAULT false,
    PRIMARY KEY(role_id,menu_id),
    CHECK(NOT can_edit OR can_read),
    CHECK(NOT can_show OR can_read)
);
CREATE TABLE IF NOT EXISTS sessions (
    token_hash TEXT PRIMARY KEY,
    user_id BIGINT REFERENCES users(id) ON DELETE CASCADE,
    csrf TEXT NOT NULL,
    expires_at BIGINT NOT NULL
);
CREATE INDEX IF NOT EXISTS sessions_expiry ON sessions(expires_at);
CREATE TABLE IF NOT EXISTS login_attempts (
    email TEXT PRIMARY KEY,
    attempts BIGINT NOT NULL DEFAULT 0,
    since BIGINT NOT NULL
);
INSERT INTO schema_migrations(version) VALUES(1) ON CONFLICT(version) DO NOTHING;

INSERT INTO roles(id,name,description) VALUES
    (1,'Super Admin','Pemilik akses penuh. Role sistem yang dilindungi.'),
    (2,'Teknisi','Role awal untuk tim IT. Atur akses sesuai tanggung jawab.'),
    (3,'Pembaca','Role awal dengan akses baca ringkasan.')
ON CONFLICT(id) DO NOTHING;

INSERT INTO menus(id,name,path,section,position,system) VALUES
    (1,'Ringkasan','/','Workspace',10,true),
    (2,'Master User','/users','Administrasi',20,true),
    (3,'Master Role','/roles','Administrasi',30,true),
    (4,'Master Menu','/menus','Administrasi',40,true)
ON CONFLICT(id) DO NOTHING;

INSERT INTO permissions(role_id,menu_id,can_show,can_read,can_edit)
SELECT r.id,m.id,m.id=1,m.id=1,false
FROM roles r CROSS JOIN menus m
WHERE r.id IN (2,3) AND m.id IN (1,2,3,4)
ON CONFLICT(role_id,menu_id) DO NOTHING;

SELECT setval(pg_get_serial_sequence('roles','id'),
    GREATEST((SELECT MAX(id) FROM roles),(SELECT last_value FROM roles_id_seq)));
SELECT setval(pg_get_serial_sequence('menus','id'),
    GREATEST((SELECT MAX(id) FROM menus),(SELECT last_value FROM menus_id_seq)));

INSERT INTO schema_migrations(version) VALUES(2) ON CONFLICT(version) DO NOTHING;

CREATE TABLE IF NOT EXISTS applications (
    id BIGSERIAL PRIMARY KEY,
    code VARCHAR(30) NOT NULL CHECK(code ~ '^[A-Z0-9][A-Z0-9._-]{0,29}$'),
    name VARCHAR(120) NOT NULL CHECK(char_length(btrim(name)) BETWEEN 2 AND 120),
    active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX IF NOT EXISTS applications_code_unique ON applications(lower(code));

CREATE TABLE IF NOT EXISTS ts_helpdesk (
    id BIGSERIAL PRIMARY KEY,
    application_id BIGINT NOT NULL REFERENCES applications(id) ON DELETE RESTRICT,
    trouble TEXT NOT NULL CHECK(char_length(btrim(trouble)) BETWEEN 1 AND 10000),
    troubleshooting TEXT NOT NULL DEFAULT '' CHECK(char_length(troubleshooting) <= 20000),
    created_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
ALTER TABLE ts_helpdesk ADD COLUMN IF NOT EXISTS ticket_id BIGINT;

CREATE INDEX IF NOT EXISTS ts_helpdesk_application_created ON ts_helpdesk(application_id,created_at DESC,id DESC);
CREATE INDEX IF NOT EXISTS ts_helpdesk_created ON ts_helpdesk(created_at DESC,id DESC);

INSERT INTO menus(name,path,section,position,active,system) VALUES
    ('Master Aplikasi','/applications','Administrasi',50,true,true),
    ('TS Helpdesk','/ts-helpdesk','Operasional',60,true,true)
ON CONFLICT(path) DO NOTHING;

-- Role biasa dimulai tanpa akses. Super Admin memiliki akses penuh dari aturan aplikasi.
INSERT INTO schema_migrations(version) VALUES(4) ON CONFLICT(version) DO NOTHING;

CREATE TABLE IF NOT EXISTS knowledge (
    id BIGSERIAL PRIMARY KEY,
    application_id BIGINT NOT NULL REFERENCES applications(id) ON DELETE RESTRICT,
    title VARCHAR(200) NOT NULL CHECK(char_length(btrim(title)) BETWEEN 1 AND 200),
    content TEXT NOT NULL CHECK(char_length(btrim(content)) BETWEEN 1 AND 100000),
    created_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
    updated_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS knowledge_application_updated ON knowledge(application_id,updated_at DESC,id DESC);
CREATE INDEX IF NOT EXISTS knowledge_updated ON knowledge(updated_at DESC,id DESC);
INSERT INTO menus(name,path,section,position,active,system)
VALUES('Knowledge','/knowledge','Operasional',70,true,true)
ON CONFLICT(path) DO NOTHING;
INSERT INTO schema_migrations(version) VALUES(5) ON CONFLICT(version) DO NOTHING;

UPDATE roles r
SET name = names.new_name
FROM (VALUES ('spv it helpdesk','SPV'),('manajer it','Manajer')) AS names(old_name,new_name)
WHERE lower(r.name) = names.old_name;

INSERT INTO schema_migrations(version) VALUES(16) ON CONFLICT(version) DO NOTHING;

CREATE TABLE IF NOT EXISTS tickets (
    id BIGSERIAL PRIMARY KEY,
    application_id BIGINT NOT NULL REFERENCES applications(id) ON DELETE RESTRICT,
    kind VARCHAR(12) NOT NULL CHECK(kind IN ('request','complaint')),
    title VARCHAR(200) NOT NULL CHECK(char_length(btrim(title)) BETWEEN 1 AND 200),
    description TEXT NOT NULL CHECK(char_length(btrim(description)) BETWEEN 1 AND 10000),
    status VARCHAR(24) NOT NULL DEFAULT 'pending_spv'
        CHECK(status IN ('pending_spv','pending_manager','approved','in_progress','resolved','rejected_spv','rejected_manager')),
    requester_id BIGINT REFERENCES users(id) ON DELETE SET NULL,
    requester_name TEXT NOT NULL,
    spv_approved_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
    manager_approved_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
    assigned_to BIGINT REFERENCES users(id) ON DELETE SET NULL,
    assigned_name TEXT NOT NULL DEFAULT '',
    resolution TEXT NOT NULL DEFAULT '' CHECK(char_length(resolution)<=20000),
    resolved_by BIGINT REFERENCES users(id) ON DELETE SET NULL,
    resolved_name TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    resolved_at TIMESTAMPTZ,
    CHECK(status<>'resolved' OR (resolved_at IS NOT NULL AND char_length(btrim(resolution))>0))
);
CREATE INDEX IF NOT EXISTS tickets_status_created ON tickets(status,created_at DESC,id DESC);
CREATE INDEX IF NOT EXISTS tickets_requester_created ON tickets(requester_id,created_at DESC,id DESC);
CREATE INDEX IF NOT EXISTS tickets_application ON tickets(application_id);
CREATE TABLE IF NOT EXISTS ticket_events (
    id BIGSERIAL PRIMARY KEY,
    ticket_id BIGINT NOT NULL REFERENCES tickets(id) ON DELETE RESTRICT,
    actor_id BIGINT REFERENCES users(id) ON DELETE SET NULL,
    actor_name TEXT NOT NULL,
    from_status VARCHAR(24),
    to_status VARCHAR(24) NOT NULL,
    note TEXT NOT NULL DEFAULT '' CHECK(char_length(note)<=20000),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS ticket_events_ticket ON ticket_events(ticket_id,id);
INSERT INTO roles(name,description) VALUES
    ('Pemohon Helpdesk','Mengajukan permintaan atau keluhan dan melihat tiket milik sendiri.'),
    ('SPV','Menyetujui tiket pada tahap SPV.'),
    ('Manajer','Menyetujui tiket pada tahap manajer.')
ON CONFLICT DO NOTHING;
INSERT INTO menus(name,path,section,position,active,system) VALUES
    ('Pengajuan Tiket','/tickets','Operasional',80,true,true),
    ('Approval SPV','/approvals/spv','Approval',90,true,true),
    ('Approval Manajer IT','/approvals/manager','Approval',100,true,true)
ON CONFLICT(path) DO NOTHING;
-- Izin baru ditambahkan tanpa mengubah konfigurasi izin yang sudah ada.
INSERT INTO permissions(role_id,menu_id,can_show,can_read,can_edit)
SELECT r.id,m.id,true,true,
    CASE WHEN lower(r.name)='pemohon helpdesk' THEN m.path='/tickets'
         WHEN lower(r.name)='teknisi' THEN m.path='/ts-helpdesk'
         WHEN lower(r.name)='spv' THEN m.path IN ('/tickets','/approvals/spv')
         WHEN lower(r.name)='manajer' THEN m.path IN ('/tickets','/approvals/manager')
         ELSE false END
FROM roles r CROSS JOIN menus m
WHERE (lower(r.name)='pemohon helpdesk' AND m.path='/tickets')
   OR (lower(r.name)='teknisi' AND m.path='/ts-helpdesk')
   OR (lower(r.name)='spv' AND m.path IN ('/tickets','/ts-helpdesk','/approvals/spv'))
   OR (lower(r.name)='manajer' AND m.path IN ('/tickets','/ts-helpdesk','/approvals/manager'))
ON CONFLICT(role_id,menu_id) DO NOTHING;
INSERT INTO schema_migrations(version) VALUES(6) ON CONFLICT(version) DO NOTHING;

ALTER TABLE users
    ADD COLUMN IF NOT EXISTS division VARCHAR(100) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS job_title VARCHAR(100) NOT NULL DEFAULT '';

INSERT INTO schema_migrations(version) VALUES(12) ON CONFLICT(version) DO NOTHING;

CREATE TABLE IF NOT EXISTS divisions (
    id BIGSERIAL PRIMARY KEY,
    code VARCHAR(20) NOT NULL UNIQUE,
    name VARCHAR(100) NOT NULL,
    supervisor_id BIGINT REFERENCES users(id) ON DELETE SET NULL,
    manager_id BIGINT REFERENCES users(id) ON DELETE SET NULL,
    CHECK (supervisor_id <> manager_id)
);
CREATE TABLE IF NOT EXISTS job_titles (
    id BIGSERIAL PRIMARY KEY,
    code VARCHAR(20) NOT NULL UNIQUE,
    name VARCHAR(100) NOT NULL
);
INSERT INTO divisions(code,name) VALUES ('AR','Account Receivable'),('IT','Information Technology')
ON CONFLICT (code) DO NOTHING;
INSERT INTO job_titles(code,name) VALUES ('STAFF','Staff'),('SPV','Supervisor'),('MGR','Manajer')
ON CONFLICT (code) DO NOTHING;

ALTER TABLE users
    ADD COLUMN IF NOT EXISTS division_id BIGINT REFERENCES divisions(id) ON DELETE RESTRICT,
    ADD COLUMN IF NOT EXISTS job_title_id BIGINT REFERENCES job_titles(id) ON DELETE RESTRICT;

INSERT INTO menus(name,path,section,position,active,system) VALUES
    ('Master Divisi','/divisions','Administrasi',45,true,true),
    ('Master Jabatan','/job-titles','Administrasi',46,true,true)
ON CONFLICT (path) DO NOTHING;

INSERT INTO schema_migrations(version) VALUES(13) ON CONFLICT(version) DO NOTHING;

ALTER TABLE tickets
    ADD COLUMN IF NOT EXISTS division_id BIGINT REFERENCES divisions(id) ON DELETE RESTRICT,
    ADD COLUMN IF NOT EXISTS division_supervisor_id BIGINT REFERENCES users(id) ON DELETE RESTRICT,
    ADD COLUMN IF NOT EXISTS division_manager_id BIGINT REFERENCES users(id) ON DELETE RESTRICT,
    ADD COLUMN IF NOT EXISTS it_supervisor_id BIGINT REFERENCES users(id) ON DELETE RESTRICT,
    ADD COLUMN IF NOT EXISTS it_manager_id BIGINT REFERENCES users(id) ON DELETE RESTRICT;

ALTER TABLE tickets ALTER COLUMN status TYPE VARCHAR(32);
ALTER TABLE ticket_events
    ALTER COLUMN from_status TYPE VARCHAR(32),
    ALTER COLUMN to_status TYPE VARCHAR(32);

ALTER TABLE tickets DROP CONSTRAINT IF EXISTS tickets_status_check;
ALTER TABLE tickets ADD CONSTRAINT tickets_status_check CHECK(status IN (
    'pending_division_spv','pending_division_manager','rejected_division_spv','rejected_division_manager',
    'pending_spv','pending_manager','approved','in_progress','resolved','rejected_spv','rejected_manager'
));

INSERT INTO schema_migrations(version) VALUES(14) ON CONFLICT(version) DO NOTHING;

UPDATE menus SET name='Approval Manajer' WHERE path='/approvals/manager';

INSERT INTO roles(name,description)
VALUES ('Manajer Divisi','Menyetujui tiket yang ditugaskan pada tahap Manajer Divisi.')
ON CONFLICT DO NOTHING;

INSERT INTO permissions(role_id,menu_id,can_show,can_read,can_edit)
SELECT r.id,m.id,true,true,m.path='/approvals/manager'
FROM roles r CROSS JOIN menus m
WHERE lower(r.name)='manajer divisi' AND m.path IN ('/approvals/manager','/tickets')
ON CONFLICT (role_id,menu_id) DO NOTHING;

INSERT INTO schema_migrations(version) VALUES(15) ON CONFLICT(version) DO NOTHING;

ALTER TABLE ts_helpdesk ADD COLUMN IF NOT EXISTS ticket_id BIGINT;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT FROM pg_constraint
        WHERE conrelid = 'ts_helpdesk'::regclass AND conname = 'ts_helpdesk_ticket_id_fkey'
    ) THEN
        ALTER TABLE ts_helpdesk ADD CONSTRAINT ts_helpdesk_ticket_id_fkey
            FOREIGN KEY (ticket_id) REFERENCES tickets(id) ON DELETE RESTRICT;
    END IF;
END
$$;

CREATE UNIQUE INDEX IF NOT EXISTS ts_helpdesk_ticket_unique ON ts_helpdesk(ticket_id);

INSERT INTO ts_helpdesk(ticket_id, application_id, trouble, troubleshooting, created_by, updated_by, created_at, updated_at)
SELECT id, application_id, title, resolution, resolved_by, resolved_by, resolved_at, resolved_at
FROM tickets WHERE status = 'resolved'
ON CONFLICT (ticket_id) DO NOTHING;

UPDATE permissions p SET can_show=false,can_read=false,can_edit=false
FROM roles r, menus m
WHERE p.role_id=r.id AND p.menu_id=m.id AND lower(r.name)='teknisi' AND m.path='/tickets';

INSERT INTO schema_migrations(version) VALUES(17) ON CONFLICT DO NOTHING;

COMMIT;
