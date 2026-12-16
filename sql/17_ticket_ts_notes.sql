-- Database Helpdesk. Jalankan setelah migrasi tiket dan Catatan TS.
BEGIN;
SET LOCAL search_path TO helpdesk, pg_catalog;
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
