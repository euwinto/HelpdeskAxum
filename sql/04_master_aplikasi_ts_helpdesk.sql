-- Jalankan seluruh script pada database Helpdesk. Tidak menghapus data lama.
BEGIN;
SET LOCAL search_path TO helpdesk, pg_catalog;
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

COMMIT;
