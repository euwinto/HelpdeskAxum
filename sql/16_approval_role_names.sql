-- Database Helpdesk.
BEGIN;
SET LOCAL search_path TO helpdesk, pg_catalog;
UPDATE roles r
SET name = names.new_name
FROM (VALUES ('spv it helpdesk','SPV'),('manajer it','Manajer')) AS names(old_name,new_name)
WHERE lower(r.name) = names.old_name;

INSERT INTO schema_migrations(version) VALUES(16) ON CONFLICT(version) DO NOTHING;

COMMIT;
