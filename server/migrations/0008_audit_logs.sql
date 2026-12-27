CREATE TABLE audit_logs (
    id            BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    property_id   UUID REFERENCES properties (id),
    module        VARCHAR(20) NOT NULL
                  CHECK (module IN ('AUTH', 'ADMIN', 'ROOM',
                      'RESERVATION', 'FRONTDESK', 'HOUSEKEEPING')),
    action        VARCHAR(60) NOT NULL,
    entity_type   VARCHAR(60) NOT NULL,
    entity_id     UUID,
    actor_user_id UUID REFERENCES users (id),
    actor_roles   TEXT[]      NOT NULL DEFAULT '{}',
    workstation   VARCHAR(100),
    reason        TEXT,
    before_data   JSONB,
    after_data    JSONB,
    occurred_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX audit_logs_property_module_idx
    ON audit_logs (property_id, module, occurred_at DESC);
CREATE INDEX audit_logs_entity_idx
    ON audit_logs (entity_type, entity_id);
CREATE INDEX audit_logs_actor_idx
    ON audit_logs (actor_user_id, occurred_at DESC);

CREATE FUNCTION audit_logs_block_change() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION 'audit_logs is append-only';
END $$;

CREATE TRIGGER audit_logs_append_only
    BEFORE UPDATE OR DELETE OR TRUNCATE ON audit_logs
    FOR EACH STATEMENT EXECUTE FUNCTION audit_logs_block_change();
