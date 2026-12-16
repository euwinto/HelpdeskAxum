-- Jalankan pada database khusus proyek login lokal, di schema helpdesk.
BEGIN;
SET LOCAL search_path TO helpdesk, pg_catalog;

DO $$
BEGIN
    IF to_regclass('helpdesk.sessions') IS NOT NULL THEN
        IF to_regclass('helpdesk.sso_session_permissions') IS NOT NULL THEN
            DELETE FROM helpdesk.sessions s
            USING helpdesk.sso_session_permissions p
            WHERE s.token_hash = p.session_hash;
        END IF;
        IF to_regclass('helpdesk.external_identities') IS NOT NULL THEN
            DELETE FROM helpdesk.sessions s
            USING helpdesk.external_identities e
            WHERE s.user_id = e.user_id;
        END IF;
    END IF;
END
$$;

DROP TABLE IF EXISTS helpdesk.keycloak_role_creation,
    helpdesk.keycloak_menu_sync,
    helpdesk.sso_session_permissions,
    helpdesk.sso_role_mappings,
    helpdesk.oidc_login_requests,
    helpdesk.external_identities;

COMMIT;
