CREATE TABLE rooms (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    property_id         UUID        NOT NULL,
    floor_id            UUID        NOT NULL,
    room_type_id        UUID        NOT NULL,
    room_number         VARCHAR(20) NOT NULL
                        CHECK (room_number <> ''
                               AND room_number = upper(btrim(room_number))),
    display_name        VARCHAR(120),
    capacity_override   SMALLINT CHECK (capacity_override >= 1),
    internal_notes      TEXT,

    occupancy_status    VARCHAR(10) NOT NULL DEFAULT 'VACANT'
                        CHECK (occupancy_status IN ('VACANT', 'OCCUPIED')),
    housekeeping_status VARCHAR(20) NOT NULL DEFAULT 'DIRTY'
                        CHECK (housekeeping_status IN ('DIRTY', 'ASSIGNED',
                            'CLEANING', 'CLEAN', 'INSPECTION_PENDING',
                            'INSPECTED', 'RE_CLEAN_REQUIRED', 'ON_HOLD')),
    maintenance_status  VARCHAR(20) NOT NULL DEFAULT 'NORMAL'
                        CHECK (maintenance_status IN ('NORMAL',
                            'OUT_OF_SERVICE', 'OUT_OF_ORDER')),
    maintenance_reason  TEXT,
    maintenance_from    TIMESTAMPTZ,
    maintenance_until   TIMESTAMPTZ,

    is_active           BOOLEAN     NOT NULL DEFAULT true,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT now(),
    version             BIGINT      NOT NULL DEFAULT 1,

    FOREIGN KEY (property_id, floor_id)
        REFERENCES floors (property_id, id),
    FOREIGN KEY (property_id, room_type_id)
        REFERENCES room_types (property_id, id),
    UNIQUE (property_id, room_number),
    UNIQUE (property_id, id),
    CHECK (maintenance_status = 'NORMAL'
           OR btrim(coalesce(maintenance_reason, '')) <> ''),
    CHECK (maintenance_until > maintenance_from)
);
