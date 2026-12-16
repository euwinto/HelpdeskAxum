-- Database Helpdesk. Jalankan SQL 04 lebih dahulu jika Master Aplikasi belum ada.
BEGIN;
SET LOCAL search_path TO helpdesk, pg_catalog;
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

COMMIT;
