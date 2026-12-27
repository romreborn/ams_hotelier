CREATE TABLE properties (
    id                    UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code                  VARCHAR(30)  NOT NULL UNIQUE,
    name                  VARCHAR(150) NOT NULL,
    address               TEXT,
    timezone              VARCHAR(64)  NOT NULL,
    currency              CHAR(3)      NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),

    check_in_time         TIME     NOT NULL DEFAULT '14:00',
    check_out_time        TIME     NOT NULL DEFAULT '12:00',
    tentative_hold_hours  SMALLINT NOT NULL DEFAULT 24
                          CHECK (tentative_hold_hours >= 0),
    no_show_time          TIME     NOT NULL DEFAULT '06:00',
    inspection_required   BOOLEAN  NOT NULL DEFAULT true,
    stayover_daily        BOOLEAN  NOT NULL DEFAULT true,
    block_unpaid_checkout BOOLEAN  NOT NULL DEFAULT true,

    is_active             BOOLEAN     NOT NULL DEFAULT true,
    created_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT now(),
    version               BIGINT      NOT NULL DEFAULT 1
);
