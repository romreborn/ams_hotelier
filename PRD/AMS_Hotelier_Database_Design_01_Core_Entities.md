# AMS Hotelier --- Database Design 01: Core Entities

**Versi:** 0.1 --- Draft\
**Tanggal:** 27 Desember 2026\
**Database:** PostgreSQL 17\
**Status:** Didesain satu entitas per satu. `properties`, `buildings`, `floors`, dan `rooms` disetujui. User, role, dan permission disetujui. `audit_logs` disetujui.

Urutan: `properties`, `buildings`, `floors`, `rooms`, lalu user, role,
permission, dan `audit_logs`. `room_types` ada di Database Design 02.

------------------------------------------------------------------------

## 1. `properties`

Satu baris mewakili satu hotel. Semua data milik hotel merujuk ke sini
lewat `property_id`.

``` sql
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
```

Catatan:

- `timezone` berisi nama IANA, misalnya `Asia/Jakarta`. Server
  memvalidasinya.
- `tentative_hold_hours = 0` berarti status `TENTATIVE` tidak menahan
  inventaris.
- `no_show_time` berlaku pada hari setelah tanggal kedatangan.
- Kolom pengaturan berasal dari item **(setting)** di
  [DECISIONS.md](../DECISIONS.md). Target waktu cleaning diatur di desain
  Housekeeping.
- Server memperbarui `updated_at` dan `version` pada setiap perubahan.
- Property tidak dihapus. Gunakan `is_active = false`.

------------------------------------------------------------------------

## 2. `buildings`

Gedung milik satu property (PRD 01 RM-02).

``` sql
CREATE TABLE buildings (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    property_id UUID         NOT NULL REFERENCES properties (id),
    code        VARCHAR(30)  NOT NULL,
    name        VARCHAR(120) NOT NULL,
    description TEXT,
    is_active   BOOLEAN     NOT NULL DEFAULT true,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    version     BIGINT      NOT NULL DEFAULT 1,
    UNIQUE (property_id, code),
    UNIQUE (property_id, id)
);
```

Catatan:

- `UNIQUE (property_id, id)` disiapkan supaya `floors` dapat memakai
  foreign key gabungan. Dengan itu, lantai tidak dapat menunjuk gedung
  milik property lain.
- Gedung dengan lantai tidak dapat dihapus karena foreign key. Gunakan
  `is_active = false`.

------------------------------------------------------------------------

## 3. `floors`

Lantai di dalam satu gedung (PRD 01 RM-03).

``` sql
CREATE TABLE floors (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    property_id   UUID        NOT NULL,
    building_id   UUID        NOT NULL,
    name          VARCHAR(60) NOT NULL,
    display_order INTEGER     NOT NULL DEFAULT 0,
    is_active     BOOLEAN     NOT NULL DEFAULT true,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    version       BIGINT      NOT NULL DEFAULT 1,
    FOREIGN KEY (property_id, building_id)
        REFERENCES buildings (property_id, id),
    UNIQUE (building_id, name),
    UNIQUE (property_id, id)
);
```

Catatan:

- `name` menampung nomor atau nama lantai, misalnya `1`, `G`, atau
  `Mezzanine`. Urutan tampilan memakai `display_order`.
- `rooms` nanti cukup merujuk ke lantai. Gedung diturunkan dari lantai,
  sehingga keduanya tidak bisa bertentangan.
- Lantai dengan kamar tidak dapat dihapus. Gunakan `is_active = false`.

------------------------------------------------------------------------

## 4. `rooms`

Unit fisik yang dijual dan ditempati (PRD 01 RM-05 dan RM-06). Tabel ini
membutuhkan `room_types` dari Database Design 02.

``` sql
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
```

Catatan:

- Nomor kamar unik per property, termasuk kamar nonaktif.
- Gedung diturunkan dari lantai.
- Kamar baru berstatus `DIRTY`, sehingga harus dicek sebelum dijual.
- `capacity_override` kosong berarti memakai `max_occupancy` room type.
- Status ketersediaan tidak disimpan. Server menghitungnya dari ketiga
  status dan reservasi.
- Satu kamar hanya menyimpan satu periode maintenance. Jadwal
  maintenance berulang atau ganda masuk modul Engineering.
- Server, bukan database, yang menjaga transisi status, permission, dan
  larangan mengaktifkan kamar saat gedung, lantai, atau room type
  nonaktif.

------------------------------------------------------------------------

## 5. User, role, dan permission

Hak akses berbasis permission, bukan nama role (PRD 01 §4). User tidak
terikat ke satu property. Role milik satu property, sehingga satu user
dapat memiliki role di beberapa property.

``` sql
CREATE TABLE users (
    id                 UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username           VARCHAR(50)  NOT NULL UNIQUE
                       CHECK (username <> ''
                              AND username = lower(btrim(username))),
    full_name          VARCHAR(150) NOT NULL,
    password_hash      TEXT         NOT NULL,
    failed_login_count SMALLINT     NOT NULL DEFAULT 0,
    locked_until       TIMESTAMPTZ,
    is_active          BOOLEAN      NOT NULL DEFAULT true,
    created_at         TIMESTAMPTZ  NOT NULL DEFAULT now(),
    updated_at         TIMESTAMPTZ  NOT NULL DEFAULT now(),
    version            BIGINT       NOT NULL DEFAULT 1
);

CREATE TABLE permissions (
    code        VARCHAR(60) PRIMARY KEY,
    module      VARCHAR(30) NOT NULL,
    description TEXT        NOT NULL
);

CREATE TABLE roles (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    property_id UUID         NOT NULL REFERENCES properties (id),
    code        VARCHAR(40)  NOT NULL,
    name        VARCHAR(100) NOT NULL,
    is_active   BOOLEAN      NOT NULL DEFAULT true,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ  NOT NULL DEFAULT now(),
    version     BIGINT       NOT NULL DEFAULT 1,
    UNIQUE (property_id, code)
);

CREATE TABLE role_permissions (
    role_id         UUID        NOT NULL REFERENCES roles (id),
    permission_code VARCHAR(60) NOT NULL REFERENCES permissions (code),
    PRIMARY KEY (role_id, permission_code)
);

CREATE TABLE user_roles (
    user_id UUID NOT NULL REFERENCES users (id),
    role_id UUID NOT NULL REFERENCES roles (id),
    PRIMARY KEY (user_id, role_id)
);

CREATE TABLE sessions (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id      UUID        NOT NULL REFERENCES users (id),
    token_hash   BYTEA       NOT NULL UNIQUE,
    workstation  VARCHAR(100),
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    last_seen_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    expires_at   TIMESTAMPTZ NOT NULL,
    revoked_at   TIMESTAMPTZ,
    CHECK (expires_at > created_at)
);
```

Catatan:

- `password_hash` berisi hash Argon2id. Password asli tidak disimpan.
- `sessions` menyimpan hash token, bukan token aslinya.
- `failed_login_count` dan `locked_until` membatasi percobaan login.
- User dan role tidak dihapus. Gunakan `is_active = false`.
- Isi `permissions` berasal dari PRD 02 §4, PRD 03 §4, dan PRD 04 §4.
- PRD 01 belum memberi kode permission. Usulan tambahan: `room.view`,
  `room.master.manage`, `room.maintenance.update`,
  `admin.user.manage`, `admin.role.manage`, dan `audit.view`.

------------------------------------------------------------------------

## 6. `audit_logs`

Satu tabel untuk semua modul (D-05). Kolom `module` dipakai untuk filter.

``` sql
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
```

Catatan:

- `property_id` kosong untuk kejadian di level sistem, misalnya login.
- `actor_user_id` kosong bila pelaku tidak diketahui, misalnya login
  dengan username yang tidak ada.
- `actor_roles` menyimpan role saat aksi dilakukan (PRD 01 RM-09).
- `before_data` dan `after_data` tidak boleh berisi password, hash, atau
  token. Nomor identitas tamu disimpan dalam bentuk masking.
- Audit ditulis dalam transaksi yang sama dengan perubahan datanya.
- Trigger mencegah perubahan lewat aplikasi. Pemilik tabel masih dapat
  menonaktifkannya, sehingga user database aplikasi di server hotel hanya
  diberi `SELECT` dan `INSERT`.
