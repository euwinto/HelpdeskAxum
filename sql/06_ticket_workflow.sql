-- Database Helpdesk. Master Aplikasi (SQL 04) harus sudah ada. Tidak menghapus data lama.
BEGIN;
SET LOCAL search_path TO helpdesk, pg_catalog;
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

COMMIT;
