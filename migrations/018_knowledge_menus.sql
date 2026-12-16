SET search_path TO helpdesk, pg_catalog;

CREATE TABLE IF NOT EXISTS application_menus (
    id BIGSERIAL PRIMARY KEY,
    application_id BIGINT NOT NULL REFERENCES applications(id) ON DELETE CASCADE,
    name VARCHAR(120) NOT NULL CHECK(char_length(btrim(name)) BETWEEN 1 AND 120),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE(application_id, name),
    UNIQUE(id, application_id)
);

ALTER TABLE knowledge ADD COLUMN IF NOT EXISTS menu_id BIGINT;

DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname='knowledge_menu_application_fk') THEN
        ALTER TABLE knowledge ADD CONSTRAINT knowledge_menu_application_fk
            FOREIGN KEY(menu_id, application_id)
            REFERENCES application_menus(id, application_id) ON DELETE RESTRICT;
    END IF;
END $$;

CREATE INDEX IF NOT EXISTS application_menus_application ON application_menus(application_id, name);
CREATE INDEX IF NOT EXISTS knowledge_menu ON knowledge(menu_id) WHERE menu_id IS NOT NULL;
INSERT INTO schema_migrations(version) VALUES(18) ON CONFLICT(version) DO NOTHING;
