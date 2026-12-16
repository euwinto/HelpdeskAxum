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
