-- Database Helpdesk. Jalankan setelah SQL organisasi dan approval.
BEGIN;
SET LOCAL search_path TO helpdesk, pg_catalog;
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

COMMIT;
