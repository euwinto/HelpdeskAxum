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
