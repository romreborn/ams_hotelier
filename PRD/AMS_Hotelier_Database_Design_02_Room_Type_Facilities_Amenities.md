# AMS Hotelier --- Database Design 02: Room Type, Facilities & Amenities

**Versi:** 0.1 --- Draft untuk review\
**Tanggal:** 26 Desember 2026\
**Database:** PostgreSQL pada local server hotel\
**Status:** `room_types` sudah menjadi migration. Tabel lain masih usulan.

------------------------------------------------------------------------

## 1. Tujuan

Dokumen ini merancang Room Type sebagai pusat konfigurasi kategori
kamar, lalu menghubungkannya dengan fasilitas kamar dan amenities.
Desain harus mendukung perbedaan antar tipe kamar, variasi fasilitas
antar kamar dalam tipe yang sama, serta kebutuhan operasional
housekeeping.

Prinsip penting: **Room Type adalah definisi produk kamar; Room adalah
unit fisik yang dijual dan ditempati.**

Contoh: - Room Type: Deluxe King - Room: 501, 502, 503 - Fasilitas
standar tipe: King Bed, AC, Smart TV, Mini Fridge - Room 503 memiliki
tambahan bathtub dan city view - Amenities standar: 2 handuk mandi, 2
botol air, 2 dental kits

------------------------------------------------------------------------

## 2. Pisahkan empat konsep

  -----------------------------------------------------------------------
  Konsep                  Makna                   Contoh
  ----------------------- ----------------------- -----------------------
  Room Type               Kategori/produk kamar   Deluxe King, Executive
                                                  Suite

  Room Facility           Fasilitas permanen atau AC, TV, bathtub,
                          atribut fisik kamar     balcony

  Hotel Facility          Fasilitas bersama milik Gym, swimming pool,
                          property                restaurant

  Amenity                 Barang habis pakai atau Shampoo, soap, bottled
                          perlengkapan yang       water, towel
                          disediakan              
  -----------------------------------------------------------------------

**Catatan desain:** - Tempat tidur, ukuran kamar, view, smoking policy,
dan kapasitas lebih tepat menjadi atribut/fitur kamar, bukan stok
amenity. - Amenities perlu aturan kuantitas dan frekuensi pengisian. -
Linen seperti handuk dan bedsheet dapat dikonfigurasi sebagai amenity
operasional, tetapi pengelolaan laundry/stock linen penuh dapat menjadi
modul terpisah. - Hotel facilities tidak dicampur ke daftar fasilitas
kamar.

------------------------------------------------------------------------

## 3. Relasi konseptual

``` mermaid
erDiagram
    PROPERTIES ||--o{ ROOM_TYPES : offers
    ROOM_TYPES ||--o{ ROOMS : groups
    ROOM_TYPES ||--o{ ROOM_TYPE_FACILITIES : defines
    FACILITY_CATALOG ||--o{ ROOM_TYPE_FACILITIES : referenced
    ROOMS ||--o{ ROOM_FACILITY_OVERRIDES : customizes
    FACILITY_CATALOG ||--o{ ROOM_FACILITY_OVERRIDES : referenced

    ROOM_TYPES ||--o{ ROOM_TYPE_AMENITY_RULES : includes
    AMENITY_CATALOG ||--o{ ROOM_TYPE_AMENITY_RULES : referenced
    ROOMS ||--o{ ROOM_AMENITY_OVERRIDES : customizes
    AMENITY_CATALOG ||--o{ ROOM_AMENITY_OVERRIDES : referenced

    PROPERTIES ||--o{ PROPERTY_FACILITIES : provides
    FACILITY_CATALOG ||--o{ PROPERTY_FACILITIES : referenced

    ROOM_TYPES ||--o{ RESERVATION_ITEMS : booked_as
    ROOMS ||--o{ STAY_ROOM_ASSIGNMENTS : assigned
```

------------------------------------------------------------------------

## 4. `room_types` --- kategori kamar

  Kolom                    Tipe PostgreSQL   Aturan
  ------------------------ ----------------- --------------------------------
  id                       UUID              PK
  property_id              UUID              FK properties, NOT NULL
  code                     VARCHAR(30)       NOT NULL
  name                     VARCHAR(120)      NOT NULL
  description              TEXT              NULL
  short_description        VARCHAR(300)      NULL
  max_adults               SMALLINT          NOT NULL DEFAULT 2
  max_children             SMALLINT          NOT NULL DEFAULT 0
  max_occupancy            SMALLINT          NOT NULL
  room_size_sqm            NUMERIC(7,2)      NULL
  bed_configuration        VARCHAR(40)       NULL
  smoking_policy           VARCHAR(20)       NOT NULL DEFAULT `NON_SMOKING`
  default_view             VARCHAR(40)       NULL
  default_check_in_time    TIME              NULL
  default_check_out_time   TIME              NULL
  is_sellable              BOOLEAN           NOT NULL DEFAULT true
  is_active                BOOLEAN           NOT NULL DEFAULT true
  display_order            INTEGER           NOT NULL DEFAULT 0
  created_at               TIMESTAMPTZ       NOT NULL
  updated_at               TIMESTAMPTZ       NOT NULL
  version                  BIGINT            NOT NULL DEFAULT 1

Unique: `(property_id, code)`.

``` sql
CREATE TABLE room_types (
    id                     UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    property_id            UUID         NOT NULL REFERENCES properties (id),
    code                   VARCHAR(30)  NOT NULL,
    name                   VARCHAR(120) NOT NULL,
    description            TEXT,
    short_description      VARCHAR(300),
    max_adults             SMALLINT NOT NULL DEFAULT 2 CHECK (max_adults >= 1),
    max_children           SMALLINT NOT NULL DEFAULT 0 CHECK (max_children >= 0),
    max_occupancy          SMALLINT NOT NULL,
    room_size_sqm          NUMERIC(7,2) CHECK (room_size_sqm > 0),
    bed_configuration      VARCHAR(40),
    smoking_policy         VARCHAR(20) NOT NULL DEFAULT 'NON_SMOKING'
                           CHECK (smoking_policy IN ('NON_SMOKING',
                               'SMOKING_ALLOWED', 'DESIGNATED_AREA_ONLY')),
    default_view           VARCHAR(40),
    default_check_in_time  TIME,
    default_check_out_time TIME,
    is_sellable            BOOLEAN     NOT NULL DEFAULT true,
    is_active              BOOLEAN     NOT NULL DEFAULT true,
    display_order          INTEGER     NOT NULL DEFAULT 0,
    created_at             TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at             TIMESTAMPTZ NOT NULL DEFAULT now(),
    version                BIGINT      NOT NULL DEFAULT 1,
    CHECK (max_occupancy >= max_adults),
    UNIQUE (property_id, code),
    UNIQUE (property_id, id)
);
```

`bed_configuration` sebaiknya memakai lookup/configuration bila hotel
perlu mendukung kombinasi fleksibel seperti 1 King, 2 Twin, 1 Queen +
sofa bed. Untuk MVP, string terkontrol dapat digunakan, lalu
dinormalisasi pada iterasi berikutnya.

`smoking_policy`: `NON_SMOKING`, `SMOKING_ALLOWED`,
`DESIGNATED_AREA_ONLY`.

**Validasi:** - `max_occupancy >= 1`. - `max_occupancy >= max_adults`. -
`room_size_sqm > 0` jika diisi. - Room Type yang sudah dipakai transaksi
tidak boleh dihapus; gunakan `is_active=false`.

------------------------------------------------------------------------

## 5. Katalog fasilitas

### 5.1 `facility_catalog`

Satu katalog untuk fasilitas kamar dan fasilitas hotel, dengan kategori
dan scope yang jelas.

  Kolom           Tipe PostgreSQL   Aturan
  --------------- ----------------- -------------------------
  id              UUID              PK
  property_id     UUID              FK properties, NOT NULL
  code            VARCHAR(40)       NOT NULL
  name            VARCHAR(120)      NOT NULL
  description     TEXT              NULL
  category        VARCHAR(40)       NOT NULL
  allowed_scope   VARCHAR(20)       NOT NULL
  icon_key        VARCHAR(80)       NULL
  is_active       BOOLEAN           NOT NULL DEFAULT true
  display_order   INTEGER           NOT NULL DEFAULT 0

Unique: `(property_id, code)`.

Contoh `category`: - `CLIMATE`: Air Conditioning, Ceiling Fan -
`ENTERTAINMENT`: Smart TV, Cable TV - `BATHROOM`: Bathtub, Rain Shower,
Hair Dryer - `CONNECTIVITY`: Wi-Fi, Ethernet - `FOOD_AND_BEVERAGE`: Mini
Fridge, Coffee Maker - `ACCESSIBILITY`: Wheelchair Accessible - `VIEW`:
City View, Sea View, Garden View - `PROPERTY_LEISURE`: Swimming Pool,
Gym - `PROPERTY_BUSINESS`: Meeting Room, Business Center -
`PROPERTY_DINING`: Restaurant, Bar

`allowed_scope`: `ROOM`, `PROPERTY`, `BOTH`.

Fasilitas dengan scope `ROOM` tidak boleh ditautkan sebagai fasilitas
property dan sebaliknya.

### 5.2 `room_type_facilities`

Fasilitas standar yang dijanjikan untuk semua kamar dalam Room Type.

  Kolom            Tipe PostgreSQL   Aturan
  ---------------- ----------------- -------------------------------
  id               UUID              PK
  room_type_id     UUID              FK room_types, NOT NULL
  facility_id      UUID              FK facility_catalog, NOT NULL
  is_included      BOOLEAN           NOT NULL DEFAULT true
  is_highlighted   BOOLEAN           NOT NULL DEFAULT false
  notes            TEXT              NULL

Unique: `(room_type_id, facility_id)`.

### 5.3 `room_facility_overrides`

Untuk kamar tertentu yang berbeda dari fasilitas standar tipe kamar.

  Kolom           Tipe PostgreSQL   Aturan
  --------------- ----------------- -------------------------------
  id              UUID              PK
  room_id         UUID              FK rooms, NOT NULL
  facility_id     UUID              FK facility_catalog, NOT NULL
  override_type   VARCHAR(20)       NOT NULL
  notes           TEXT              NULL

`override_type`: `ADD`, `REMOVE`, `UNAVAILABLE_TEMPORARILY`.

Unique: `(room_id, facility_id)`.

**Contoh:** semua Deluxe King memiliki shower, tetapi kamar 503 juga
memiliki bathtub. Maka bathtub dapat menjadi override `ADD`. Jika TV
kamar 502 rusak sementara, catat `UNAVAILABLE_TEMPORARILY`; jangan
mengubah definisi seluruh Room Type.

------------------------------------------------------------------------

## 6. Hotel / Property Facilities

### 6.1 `property_facilities`

  Kolom                  Tipe PostgreSQL   Aturan
  ---------------------- ----------------- -------------------------------
  id                     UUID              PK
  property_id            UUID              FK properties, NOT NULL
  facility_id            UUID              FK facility_catalog, NOT NULL
  description            TEXT              NULL
  location_description   VARCHAR(200)      NULL
  opening_time           TIME              NULL
  closing_time           TIME              NULL
  availability_notes     TEXT              NULL
  is_available           BOOLEAN           NOT NULL DEFAULT true
  requires_reservation   BOOLEAN           NOT NULL DEFAULT false
  is_paid                BOOLEAN           NOT NULL DEFAULT false
  price_amount           NUMERIC(12,2)     NULL
  price_currency         CHAR(3)           NULL

Unique: `(property_id, facility_id)`.

Contoh: - Swimming Pool --- lantai 3 --- pukul operasional sesuai aturan
hotel. - Gym --- lantai 2 --- gratis untuk tamu. - Meeting Room ---
gedung B --- perlu reservasi dan mungkin berbayar.

Jam operasional sederhana dapat disimpan di sini. Jika fasilitas
memiliki jadwal mingguan, slot booking, kapasitas, atau maintenance
schedule, buat modul Facility Scheduling terpisah.

------------------------------------------------------------------------

## 7. Amenity catalog dan aturan per Room Type

### 7.1 `amenity_catalog`

  Kolom             Tipe PostgreSQL   Aturan
  ----------------- ----------------- -------------------------
  id                UUID              PK
  property_id       UUID              FK properties, NOT NULL
  code              VARCHAR(40)       NOT NULL
  name              VARCHAR(120)      NOT NULL
  category          VARCHAR(40)       NOT NULL
  unit_of_measure   VARCHAR(20)       NOT NULL
  is_consumable     BOOLEAN           NOT NULL DEFAULT true
  is_reusable       BOOLEAN           NOT NULL DEFAULT false
  is_active         BOOLEAN           NOT NULL DEFAULT true
  description       TEXT              NULL

Contoh kategori: - `BATHROOM`: soap, shampoo, dental kit, shower cap -
`BEVERAGE`: bottled water, coffee sachet, tea - `LINEN`: bath towel,
hand towel, bedsheet - `WELCOME`: welcome snack, welcome card -
`ROOM_SUPPLY`: tissue, laundry bag, slippers

### 7.2 `room_type_amenity_rules`

Aturan jumlah amenities standar berdasarkan Room Type dan jenis layanan.

  Kolom                  Tipe PostgreSQL   Aturan
  ---------------------- ----------------- ------------------------------
  id                     UUID              PK
  room_type_id           UUID              FK room_types, NOT NULL
  amenity_id             UUID              FK amenity_catalog, NOT NULL
  service_type           VARCHAR(30)       NOT NULL
  quantity               NUMERIC(10,2)     NOT NULL DEFAULT 1
  unit_of_measure        VARCHAR(20)       NOT NULL
  replenishment_policy   VARCHAR(30)       NOT NULL
  notes                  TEXT              NULL

Unique: `(room_type_id, amenity_id, service_type)`.

`service_type` contoh: - `CHECK_IN_SETUP` - `DAILY_STAYOVER` -
`TURNDOWN` - `CHECKOUT_RESET`

`replenishment_policy` contoh: - `EVERY_SERVICE` - `ON_REQUEST` -
`WHEN_EMPTY` - `ON_CHECKOUT`

**Contoh aturan Deluxe King:**

  Amenity           Check-in setup     Stayover
  --------------- ---------------- ------------
  Bath towel                     2            2
  Hand towel                     2            2
  Bottled water                  2            2
  Shampoo                        2            0
  Dental kit                     2            0
  Tissue box                     1   When empty

Jumlah di atas hanya contoh konfigurasi, bukan standar wajib industri.

### 7.3 `room_amenity_overrides`

Untuk pengecualian pada kamar tertentu.

  Kolom            Tipe PostgreSQL   Aturan
  ---------------- ----------------- ------------------------------
  id               UUID              PK
  room_id          UUID              FK rooms, NOT NULL
  amenity_id       UUID              FK amenity_catalog, NOT NULL
  service_type     VARCHAR(30)       NOT NULL
  quantity_delta   NUMERIC(10,2)     NOT NULL DEFAULT 0
  is_excluded      BOOLEAN           NOT NULL DEFAULT false
  notes            TEXT              NULL

Contoh: kamar VIP 501 mendapatkan tambahan 2 botol air setiap hari.
Gunakan override `quantity_delta = 2`.

------------------------------------------------------------------------

## 8. Snapshot amenities ke housekeeping task

Jangan membaca aturan Room Type secara dinamis setiap kali task lama
dibuka. Ketika task housekeeping dibuat, sistem harus membuat snapshot
daftar amenities yang harus disiapkan.

### 8.1 `housekeeping_task_amenities`

  Kolom                   Tipe PostgreSQL   Aturan
  ----------------------- ----------------- ---------------------------------
  id                      UUID              PK
  housekeeping_task_id    UUID              FK housekeeping_tasks, NOT NULL
  amenity_id              UUID              FK amenity_catalog, NOT NULL
  amenity_name_snapshot   VARCHAR(120)      NOT NULL
  required_quantity       NUMERIC(10,2)     NOT NULL
  prepared_quantity       NUMERIC(10,2)     NOT NULL DEFAULT 0
  unit_of_measure         VARCHAR(20)       NOT NULL
  status                  VARCHAR(20)       NOT NULL DEFAULT `PENDING`
  notes                   TEXT              NULL

Status: `PENDING`, `PREPARED`, `MISSING`, `NOT_APPLICABLE`.

Snapshot memastikan perubahan konfigurasi amenities tidak mengubah tugas
housekeeping yang sudah dibuat.

### 8.2 Cara menghitung kebutuhan

1.  Tentukan Room Type kamar.
2.  Ambil rules berdasarkan `service_type` task.
3.  Terapkan override untuk room tertentu.
4.  Terapkan policy layanan hotel dan guest request yang disetujui.
5.  Simpan hasil final sebagai snapshot pada task.
6.  Housekeeping mengonfirmasi jumlah yang disiapkan.

Inventory stok fisik dan pengurangan stok gudang belum menjadi tanggung
jawab tabel ini. Integrasi ke Inventory & Procurement dapat dibuat pada
fase berikutnya.

------------------------------------------------------------------------

## 9. Contoh konfigurasi end-to-end

**Property:** Hotel Example

**Room Type:** Deluxe King - Kapasitas: 2 dewasa + 1 anak sesuai policy
hotel. - Luas: 28 meter persegi. - Bed: 1 King. - Smoking:
Non-smoking. - Default view: City View.

**Fasilitas standar:** - Air Conditioning - Smart TV - Wi-Fi - Mini
Fridge - Coffee Maker - Rain Shower - Hair Dryer

**Amenities check-in:** - 2 Bath Towels - 2 Hand Towels - 2 Bottled
Waters - 2 Dental Kits - 2 Shampoo Bottles - 1 Tissue Box

**Property facilities:** - Swimming Pool - Gym - Restaurant - Meeting
Room

**Room exception:** - Room 501: tambahan bathtub. - Room 502: mini
fridge sementara tidak tersedia. - Room 503: tambahan 2 botol air untuk
welcome setup.

Dengan model ini, Room Type menjadi konfigurasi default, sedangkan Room
menyimpan pengecualian aktual.

------------------------------------------------------------------------

## 10. Query/read model yang dibutuhkan

### 10.1 Room Type detail

API/UI perlu menggabungkan: - data Room Type; - fasilitas standar; -
amenities rules; - jumlah kamar aktif; - jumlah kamar yang sellable; -
jumlah kamar yang ready/available menurut tanggal.

### 10.2 Room detail

Tampilkan: - Room Type default; - facility overrides; - status
occupancy, housekeeping, maintenance; - amenities setup yang berlaku; -
riwayat housekeeping dan maintenance yang relevan.

### 10.3 Guest-facing room information

Informasi untuk calon tamu harus menggunakan daftar fasilitas yang
benar-benar tersedia dan disetujui untuk ditampilkan. Jangan mengekspos
internal notes, status kerusakan internal, atau data operasional.

------------------------------------------------------------------------

## 11. API yang nantinya diperlukan

-   `GET /api/v1/room-types`
-   `POST /api/v1/room-types`
-   `GET /api/v1/room-types/{id}`
-   `PATCH /api/v1/room-types/{id}`
-   `GET /api/v1/room-types/{id}/facilities`
-   `PUT /api/v1/room-types/{id}/facilities`
-   `GET /api/v1/room-types/{id}/amenity-rules`
-   `PUT /api/v1/room-types/{id}/amenity-rules`
-   `GET /api/v1/facility-catalog`
-   `POST /api/v1/facility-catalog`
-   `GET /api/v1/property-facilities`
-   `PUT /api/v1/property-facilities`
-   `GET /api/v1/amenity-catalog`
-   `POST /api/v1/amenity-catalog`
-   `GET /api/v1/rooms/{id}/facility-overrides`
-   `PUT /api/v1/rooms/{id}/facility-overrides`
-   `GET /api/v1/rooms/{id}/amenity-overrides`
-   `PUT /api/v1/rooms/{id}/amenity-overrides`

Semua perubahan konfigurasi perlu RBAC dan audit log. Endpoint `PUT`
harus mendukung optimistic concurrency menggunakan `version` atau
`If-Match`.

------------------------------------------------------------------------

## 12. Validasi dan acceptance criteria

-   [ ] Room Type memiliki kapasitas, ukuran, konfigurasi bed, dan
    smoking policy.
-   [ ] Satu Room Type dapat memiliki banyak Room.
-   [ ] Fasilitas kamar dan fasilitas hotel tidak tercampur.
-   [ ] Satu Room Type dapat memiliki banyak fasilitas standar.
-   [ ] Kamar tertentu dapat memiliki facility override tanpa mengubah
    seluruh tipe.
-   [ ] Amenities memiliki satuan ukur dan aturan jumlah.
-   [ ] Amenities dapat berbeda berdasarkan service type.
-   [ ] Kamar tertentu dapat memiliki amenity override.
-   [ ] Housekeeping task menyimpan snapshot amenities yang harus
    disiapkan.
-   [ ] Perubahan template tidak mengubah task historis.
-   [ ] Data master yang sudah dipakai transaksi dapat dinonaktifkan,
    bukan dihapus.
-   [ ] Semua perubahan konfigurasi tercatat di audit log.

------------------------------------------------------------------------

## 13. Keputusan yang perlu dikunci sebelum migration

1.  Apakah konfigurasi bed cukup berupa pilihan standar atau perlu tabel
    `room_type_beds` agar satu tipe mendukung beberapa konfigurasi?
2.  Apakah amenities seperti towel dan bedsheet ingin dihitung sebagai
    inventory sejak MVP, atau hanya checklist housekeeping dahulu?
3.  Apakah fasilitas hotel seperti pool dan gym hanya informasi, atau
    harus mendukung booking slot dan kapasitas?
4.  Apakah fasilitas yang rusak sementara cukup dicatat di room
    override, atau harus otomatis membuat Maintenance Issue?
5.  Apakah hotel pilot membutuhkan multilingual description untuk room
    type dan fasilitas?

**Rekomendasi MVP:** implementasikan katalog fasilitas, room type
facilities, property facilities, amenity rules, room overrides, dan
housekeeping snapshot. Tunda stock ledger, laundry tracking, dan
facility slot booking sampai kebutuhan hotel pilot tervalidasi.

------------------------------------------------------------------------

## 14. Next step

Setelah Room Type dan relasi fasilitas/amenities disetujui: 1. Gabungkan
desain ini ke Core Entities. 2. Finalisasi struktur Room dan relasi
floor/building. 3. Susun PostgreSQL migration dan constraints. 4. Lanjut
ke API Specification untuk Room Master.
