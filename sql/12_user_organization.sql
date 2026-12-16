-- Database Helpdesk.
BEGIN;
SET LOCAL search_path TO helpdesk, pg_catalog;
ALTER TABLE users
    ADD COLUMN IF NOT EXISTS division VARCHAR(100) NOT NULL DEFAULT '',
    ADD COLUMN IF NOT EXISTS job_title VARCHAR(100) NOT NULL DEFAULT '';

INSERT INTO schema_migrations(version) VALUES(12) ON CONFLICT(version) DO NOTHING;

COMMIT;
