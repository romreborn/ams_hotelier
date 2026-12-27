# AMS Hotelier --- Database Design 01: Core Entities

**Versi:** 0.1 --- Draft\
**Tanggal:** 27 Desember 2026\
**Database:** PostgreSQL 17\
**Status:** Didesain satu entitas per satu. `properties` dan `buildings` disetujui. `floors` menunggu review.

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
