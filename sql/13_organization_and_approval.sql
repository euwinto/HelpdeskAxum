-- Database Helpdesk. Jalankan setelah modul tiket (SQL 06).
BEGIN;
SET LOCAL search_path TO helpdesk, pg_catalog;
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

COMMIT;
