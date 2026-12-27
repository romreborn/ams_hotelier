# AMS Hotelier --- PRD 02: Reservation Management

**Dokumen:** Product Requirements Document (PRD)\
**Versi:** 0.1 --- Draft\
**Tanggal:** 26 Desember 2026\
**Status:** Draft untuk review\
**Produk:** AMS Hotelier --- Offline-First Hotel Operations Platform\
**Dependensi:** PRD 01 --- Room Master Management

------------------------------------------------------------------------

## 1. Ringkasan Produk

Reservation Management mengelola siklus pemesanan kamar sejak pencarian
ketersediaan hingga reservasi dikonfirmasi, diubah, dibatalkan, atau
ditandai no-show.

Modul ini menggunakan data kamar dan tipe kamar dari Room Master.
Reservation menjadi sumber utama informasi rencana kedatangan dan
periode penggunaan kamar, sedangkan Front Desk menggunakan reservasi
untuk proses check-in.

AMS Hotelier berjalan dengan satu local server per hotel. Seluruh operasi
reservasi inti harus tetap tersedia melalui LAN tanpa internet.

**Prinsip utama:** - Ketersediaan dihitung berdasarkan tanggal menginap,
kapasitas, status kamar, dan reservasi yang sudah mengikat inventaris. -
Sistem mencegah double booking melalui validasi server dan transaksi
database. - Reservasi dapat dibuat tanpa langsung menetapkan nomor
kamar. - Perubahan reservasi harus menyimpan histori. - Status reservasi
tidak boleh disamakan dengan status fisik kamar. - Cloud tidak menjadi
dependensi untuk membuat atau mengelola reservasi lokal.

## 2. Tujuan

1.  Mencatat reservasi individu, walk-in, grup, dan corporate.
2.  Menampilkan ketersediaan kamar atau tipe kamar untuk rentang tanggal
    tertentu.
3.  Mencegah alokasi inventaris melebihi kapasitas yang tersedia.
4.  Mendukung perubahan tanggal, tipe kamar, jumlah tamu, dan detail
    pemesan.
5.  Mengelola deposit, jaminan, cancellation, dan no-show secara
    terstruktur.
6.  Menyediakan daftar arrival, departure, in-house, dan reservation
    forecast.
7.  Menghubungkan reservasi dengan Guest Profile, Room Master, Front
    Desk, dan billing.

## 3. Di Luar Cakupan

Tidak termasuk dalam PRD versi awal: - Channel manager dan sinkronisasi
OTA. - Booking engine publik dan pembayaran online. - Dynamic pricing
dan revenue management lanjutan. - Integrasi PMS eksternal. - Corporate
contract dan negotiated rate yang kompleks. - Loyalty points dan
redemption. - Penagihan akuntansi penuh. - Multi-property inventory
dalam satu transaksi.

Fitur tersebut dapat direncanakan sebagai fase lanjutan.

## 4. Aktor dan Hak Akses

  -----------------------------------------------------------------------
  Role                                Hak akses Reservation
  ----------------------------------- -----------------------------------
  Owner / General Manager             Melihat laporan dan reservasi;
                                      akses khusus sesuai permission

  Hotel Manager                       Melihat dan mengelola reservasi
                                      sesuai kewenangan

  Front Office Manager                Membuat, mengubah, membatalkan, dan
                                      mengawasi reservasi

  Reservation Agent                   Membuat dan mengubah reservasi

  Receptionist                        Melihat reservasi dan membuat
                                      walk-in sesuai izin

  Finance / Cashier                   Melihat dan mencatat deposit atau
                                      pembayaran sesuai permission

  Auditor                             Melihat histori dan laporan tanpa
                                      mengubah data

  System Administrator                Mengelola sistem; tidak otomatis
                                      memiliki hak mengubah transaksi
                                      bisnis
  -----------------------------------------------------------------------

Permission harus granular, antara lain: - `reservation.view` -
`reservation.create` - `reservation.update` - `reservation.cancel` -
`reservation.confirm` - `reservation.override_availability` -
`reservation.mark_no_show` - `reservation.record_deposit` -
`reservation.view_rates` - `reservation.view_guest_sensitive_data`

Override ketersediaan dan perubahan berisiko tinggi harus dibatasi,
memerlukan alasan, dan tercatat dalam audit trail.

## 5. Terminologi dan Model Reservasi

### 5.1 Tanggal menginap

-   **Arrival date:** tanggal tamu dijadwalkan tiba.
-   **Departure date:** tanggal tamu dijadwalkan meninggalkan hotel.
-   **Stay dates:** rentang malam yang digunakan.
-   **Nights:** jumlah malam antara arrival dan departure.

Validasi: - Arrival date harus sebelum departure date. - Durasi menginap
minimal satu malam untuk reservasi menginap standar. - Perhitungan
menggunakan zona waktu properti. - Periode menginap menggunakan interval
`[arrival_date, departure_date)`. Artinya kamar dapat dipesan tamu
berikutnya pada tanggal departure setelah proses operasional checkout
sesuai aturan hotel.

### 5.2 Reservation dan room assignment

Reservasi dapat dibuat pada tingkat: 1. **Room type reservation:**
inventaris tipe kamar dipesan, nomor kamar ditentukan kemudian. 2.
**Specific room reservation:** nomor kamar tertentu dikunci untuk
reservasi jika hotel mengizinkan.

Default MVP: reservasi mengikat inventaris pada tingkat room type. Room
assignment dapat dilakukan sebelum kedatangan atau saat check-in.

### 5.3 Reservation status

Status yang disarankan: - `DRAFT` --- belum dikonfirmasi dan belum
mengikat inventaris. - `TENTATIVE` --- menunggu jaminan atau
persetujuan; kebijakan apakah mengikat inventaris harus dapat
dikonfigurasi. - `CONFIRMED` --- terkonfirmasi dan mengikat
inventaris. - `CHECKED_IN` --- tamu sudah check-in. - `CHECKED_OUT` ---
masa inap selesai. - `CANCELLED` --- dibatalkan. - `NO_SHOW` --- tamu
tidak datang sesuai kebijakan. - `WAITLISTED` --- masuk daftar tunggu
dan tidak mengikat inventaris.

Status reservasi tidak boleh diedit bebas. Perubahan harus melalui aksi
yang valid.

## 6. Fitur Fungsional

### RSV-01 --- Reservation Search / Availability

Pengguna dapat mencari ketersediaan berdasarkan: - Arrival date. -
Departure date. - Jumlah kamar. - Jumlah dewasa dan anak. - Room type. -
Preferensi bed atau fasilitas jika tersedia.

Hasil pencarian menampilkan: - Tipe kamar. - Kapasitas. - Jumlah unit
yang dapat dipesan. - Tarif dasar atau rate plan yang tersedia. -
Batasan minimum/maximum stay jika dikonfigurasi. - Peringatan jika
inventaris terbatas.

Sistem harus menghitung ketersediaan dari inventaris aktif yang dapat
dijual, dikurangi reservasi yang mengikat inventaris dan kamar yang
tidak dapat dijual.

### RSV-02 --- Create Reservation

Data minimum: - Reservation number yang dibuat sistem. - Guest utama
atau pemesan. - Kontak pemesan sesuai kebijakan hotel. - Arrival dan
departure date. - Jumlah dewasa dan anak. - Room type. - Jumlah kamar. -
Rate plan atau tarif yang dipilih. - Sumber reservasi. - Catatan dan
special request opsional. - Status reservasi.

Guest profile dapat dicari atau dibuat ketika reservasi dibuat. Sistem
harus menghindari pembuatan profil duplikat dengan memberikan peringatan
jika terdapat kecocokan data.

### RSV-03 --- Reservation Confirmation

-   Reservasi dapat dikonfirmasi oleh pengguna yang berwenang.
-   Sistem memvalidasi ulang ketersediaan saat konfirmasi.
-   Nomor konfirmasi unik.
-   Sistem menyimpan waktu konfirmasi dan pengguna yang melakukan aksi.
-   Konfirmasi tidak boleh berhasil jika inventaris tidak tersedia.
-   Bukti konfirmasi dapat dicetak atau diekspor; pengiriman
    email/WhatsApp termasuk integrasi fase berikutnya.

### RSV-04 --- Modify Reservation

Pengguna berizin dapat mengubah: - Tanggal kedatangan dan
keberangkatan. - Jumlah tamu. - Room type dan jumlah kamar. - Rate
plan/tarif sesuai kewenangan. - Guest details. - Special request. -
Catatan internal.

Setiap perubahan yang memengaruhi inventaris atau harga harus: 1.
Memvalidasi ulang ketersediaan. 2. Menghitung ulang estimasi biaya. 3.
Menampilkan ringkasan perubahan sebelum disimpan. 4. Menyimpan nilai
sebelum dan sesudah. 5. Mencatat pengguna, waktu, dan alasan jika
diwajibkan.

Jika reservasi sudah `CHECKED_IN`, perubahan tanggal atau kamar harus
mengikuti proses stay extension atau room transfer dari Front Desk,
bukan mengubah reservasi secara bebas.

### RSV-05 --- Cancel Reservation

-   Pengguna berizin dapat membatalkan reservasi yang masih dapat
    dibatalkan.
-   Alasan pembatalan wajib dipilih atau diisi.
-   Sistem menyimpan waktu dan pelaku pembatalan.
-   Inventaris dilepas setelah pembatalan berhasil disimpan.
-   Biaya pembatalan/refund dicatat sesuai kebijakan hotel; perhitungan
    kompleks dapat menjadi fase finance berikutnya.
-   Reservasi yang sudah check-in tidak dapat dibatalkan melalui alur
    ini.

### RSV-06 --- Deposit and Guarantee

MVP mendukung pencatatan: - Deposit amount. - Tanggal dan waktu
penerimaan. - Metode pembayaran. - Referensi transaksi. -
Penerima/petugas. - Status deposit.

Status deposit: - `NOT_REQUIRED` - `PENDING` - `PARTIALLY_PAID` -
`PAID` - `REFUNDED` atau `PARTIALLY_REFUNDED` bila proses refund
diaktifkan.

Pencatatan deposit pada MVP tidak harus memproses pembayaran melalui
payment gateway.

### RSV-07 --- No-show

-   Sistem menampilkan reservasi yang melewati batas waktu kedatangan
    dan belum check-in.
-   Pengguna berizin dapat menandai no-show.
-   Kebijakan grace period harus dapat dikonfigurasi.
-   Sistem meminta konfirmasi dan alasan bila diperlukan.
-   Inventaris dilepas setelah status no-show diproses sesuai kebijakan.
-   Deposit atau penalti ditangani sesuai kebijakan hotel dan dicatat
    terpisah.

### RSV-08 --- Walk-in Reservation

Walk-in dibuat oleh Front Desk melalui proses reservasi singkat: 1. Cari
atau buat guest profile. 2. Masukkan tanggal dan jumlah tamu. 3. Cari
ketersediaan. 4. Pilih tipe kamar atau kamar. 5. Masukkan tarif dan
deposit bila berlaku. 6. Buat reservasi. 7. Lanjutkan ke proses
check-in.

Walk-in tidak boleh melewati validasi inventaris.

### RSV-09 --- Group Reservation (basic)

MVP dapat mendukung satu group reference yang mengelompokkan beberapa
reservasi individu: - Group name/reference. - Contact person. - Arrival
dan departure date. - Daftar reservasi anggota. - Catatan grup.

Alokasi room block dan rooming list kompleks dapat ditunda ke fase
berikutnya.

### RSV-10 --- Reservation Calendar

Tampilan kalender atau timeline menyediakan: - Reservasi per tanggal. -
Filter status. - Filter room type. - Pencarian nama tamu atau
reservation number. - Indikator inventaris terbatas. - Navigasi tanggal.

Kalender tidak boleh menjadi satu-satunya tempat melakukan perubahan
inventaris; semua aksi tetap melalui validasi server.

### RSV-11 --- Reservation Lists and Reports

Daftar standar: - Today's arrivals. - Today's departures. - Upcoming
arrivals. - In-house guests. - Confirmed reservations. - Tentative
reservations. - Cancelled reservations. - No-show reservations. -
Reservation source summary.

Laporan harus dapat difilter berdasarkan rentang tanggal, status, room
type, dan source.

### RSV-12 --- Audit Trail

Catat: - Create, confirm, modify, cancel, no-show. - Perubahan tanggal,
jumlah tamu, room type, kamar, tarif, deposit. - Pengguna, role, waktu
server, dan client/device bila tersedia. - Nilai sebelum dan sesudah. -
Alasan override atau perubahan sensitif.

## 7. Aturan Bisnis Ketersediaan

### 7.1 Dasar perhitungan

Untuk setiap room type dan tanggal menginap:

`Available inventory = Sellable inventory - Committed reservations`

Sellable inventory harus mengecualikan kamar yang: - Nonaktif. - Out of
Order. - Tidak dapat dijual menurut konfigurasi hotel. - Terblokir untuk
periode terkait.

Committed reservations mencakup reservasi dengan status yang mengikat
inventaris, misalnya `CONFIRMED`, serta `TENTATIVE` hanya jika kebijakan
hotel menyatakan tentative menahan inventaris.

Reservasi `DRAFT`, `CANCELLED`, `NO_SHOW` setelah diproses, dan
`WAITLISTED` tidak mengikat inventaris.

### 7.2 Pencegahan double booking

-   Pemeriksaan ketersediaan di UI hanya bersifat informatif.
-   Validasi final wajib dilakukan ulang di local server saat reservasi
    dibuat atau dikonfirmasi.
-   Pengurangan inventaris dan penyimpanan reservasi harus berlangsung
    secara atomik dalam transaksi database.
-   Constraint, row locking, atau strategi concurrency yang sesuai harus
    digunakan agar dua client tidak dapat mengambil unit inventaris
    terakhir secara bersamaan.
-   Jika tidak tersedia, server menolak transaksi dan mengembalikan
    alasan yang dapat dipahami pengguna.
-   Jangan mengandalkan validasi frontend saja.

### 7.3 Perubahan tanggal

Ketika tanggal diperpanjang atau diubah: - Sistem mengecek seluruh malam
baru yang diperlukan. - Inventaris lama tidak dilepas sebelum perubahan
baru berhasil divalidasi dan disimpan. - Jika perubahan gagal, reservasi
tetap pada kondisi sebelumnya. - Perubahan harga ditampilkan sebelum
konfirmasi.

### 7.4 Room assignment

-   Room assignment harus sesuai room type dan kapasitas.
-   Kamar harus aktif dan dapat dijual selama periode yang relevan.
-   Sistem harus mengecek konflik dengan reservasi spesifik lain dan
    status kamar.
-   Assignment dapat ditunda hingga menjelang kedatangan.
-   Assignment tidak otomatis mengubah status occupancy menjadi
    `OCCUPIED`; status tersebut berubah saat check-in.

## 8. User Flow

### 8.1 Create and confirm reservation

``` mermaid
flowchart TD
    A["Open Reservation"] --> B["Enter Stay Dates and Guest Count"]
    B --> C["Search Availability"]
    C --> D{"Inventory Available?"}
    D -->|No| E["Show Alternatives / Waitlist"]
    E --> B
    D -->|Yes| F["Select Room Type and Rate"]
    F --> G["Find or Create Guest Profile"]
    G --> H["Enter Reservation Details"]
    H --> I["Review Price and Policies"]
    I --> J["Save as Draft or Confirm"]
    J --> K{"Confirm Now?"}
    K -->|No| L["Save Draft"]
    K -->|Yes| M["Server Revalidates Inventory"]
    M --> N{"Still Available?"}
    N -->|No| O["Reject and Refresh Availability"]
    O --> C
    N -->|Yes| P["Commit Reservation"]
    P --> Q["Generate Confirmation Number"]
    Q --> R["Reservation Confirmed"]
```

### 8.2 Modify reservation

``` mermaid
flowchart TD
    A["Open Reservation Detail"] --> B["Select Modify"]
    B --> C["Edit Stay / Guest / Room Type"]
    C --> D["Recalculate Price"]
    D --> E["Validate Inventory"]
    E --> F{"Valid?"}
    F -->|No| G["Show Conflict and Alternatives"]
    G --> C
    F -->|Yes| H["Show Change Summary"]
    H --> I["User Confirms"]
    I --> J["Save Transactionally"]
    J --> K["Write Audit History"]
    K --> L["Updated Reservation"]
```

### 8.3 Cancel reservation

``` mermaid
flowchart TD
    A["Open Reservation"] --> B["Select Cancel"]
    B --> C["Check Current Status and Policy"]
    C --> D["Enter Cancellation Reason"]
    D --> E["Confirm Cancellation"]
    E --> F["Update Status to CANCELLED"]
    F --> G["Release Committed Inventory"]
    G --> H["Record Audit Trail"]
```

## 9. UI / Screen Requirements

### 9.1 Reservation Search

Field: - Arrival date. - Departure date. - Adults. - Children. - Number
of rooms. - Room type (optional).

Hasil: - Room type. - Capacity. - Available units. - Rate/estimated
price. - Restriction or availability warning.

### 9.2 Reservation List

Kolom minimum: - Reservation Number. - Guest Name. - Arrival. -
Departure. - Nights. - Room Type. - Rooms. - Guest Count. - Reservation
Status. - Deposit Status. - Booking Source.

Filter: - Date range. - Status. - Room type. - Guest. - Reservation
source.

### 9.3 Reservation Detail

Tab: - Overview. - Guest. - Stay Details. - Room Assignment. - Rate and
Charges. - Deposit. - Activity History.

Tombol aksi ditampilkan berdasarkan status dan permission.

### 9.4 Reservation Calendar

-   Tampilan harian/mingguan/bulanan sesuai kebutuhan.
-   Ringkasan jumlah reservasi.
-   Filter room type dan status.
-   Indikator tanggal dengan inventaris rendah.
-   Tidak mengizinkan drag-and-drop mengubah reservasi tanpa dialog
    validasi dan konfirmasi.

### 9.5 Arrival / Departure Board

-   Daftar kedatangan dan keberangkatan.
-   Status kesiapan kamar.
-   Catatan khusus.
-   Indikator VIP bila modul Guest Profile tersedia.
-   Shortcut ke detail reservasi dan Front Desk.

## 10. Data Model Awal

Entitas utama yang disarankan:

### `reservations`

-   `id` --- UUID
-   `reservation_number` --- unique human-readable identifier
-   `guest_id`
-   `status`
-   `arrival_date`
-   `departure_date`
-   `adult_count`
-   `child_count`
-   `source`
-   `special_requests`
-   `internal_notes`
-   `created_by`
-   `confirmed_by`
-   `created_at`
-   `updated_at`
-   `version`

### `reservation_items`

-   `id`
-   `reservation_id`
-   `room_type_id`
-   `quantity`
-   `rate_plan_id` (nullable for MVP)
-   `quoted_rate`
-   `currency`
-   `created_at`

### `reservation_room_assignments`

-   `id`
-   `reservation_item_id`
-   `room_id`
-   `assignment_start`
-   `assignment_end`
-   `assignment_status`
-   `assigned_by`
-   `created_at`

### `reservation_guests`

-   `id`
-   `reservation_id`
-   `guest_id` (nullable until profile linked)
-   `guest_type`
-   `is_primary`

### `reservation_deposits`

-   `id`
-   `reservation_id`
-   `amount`
-   `currency`
-   `payment_method`
-   `reference_number`
-   `status`
-   `received_at`
-   `received_by`

### `reservation_status_history`

-   `id`
-   `reservation_id`
-   `from_status`
-   `to_status`
-   `reason`
-   `changed_by`
-   `changed_at`

### `reservation_audit_logs`

-   `id`
-   `entity_type`
-   `entity_id`
-   `action`
-   `before_data`
-   `after_data`
-   `reason`
-   `actor_id`
-   `created_at`

**Catatan:** model final harus ditinjau bersama database design. Semua
tabel transaksi perlu foreign key, index yang sesuai, dan strategi soft
delete/audit yang konsisten.

## 11. API Requirements (Draft)

Endpoint konseptual: - `GET /api/v1/availability` -
`GET /api/v1/reservations` - `POST /api/v1/reservations` -
`GET /api/v1/reservations/{id}` - `PATCH /api/v1/reservations/{id}` -
`POST /api/v1/reservations/{id}/confirm` -
`POST /api/v1/reservations/{id}/cancel` -
`POST /api/v1/reservations/{id}/no-show` -
`POST /api/v1/reservations/{id}/deposits` -
`GET /api/v1/reservations/{id}/history` -
`GET /api/v1/reservation-calendar`

Persyaratan API: - Validasi permission di server. - Validasi payload dan
tanggal. - Gunakan idempotency key untuk aksi create/confirm yang
berisiko diulang. - Gunakan version check untuk update. - Kembalikan
error code konsisten untuk inventory conflict, invalid transition,
permission denied, dan validation error. - Jangan mengembalikan data
pribadi tamu yang tidak diperlukan oleh role pemanggil.

## 12. Offline, LAN, dan Reliability

-   Reservation API berjalan di local server hotel.
-   Seluruh client LAN membaca dan menulis ke sumber data pusat yang
    sama.
-   Pembuatan dan konfirmasi reservasi tidak membutuhkan internet.
-   Jika client kehilangan koneksi ke local server, transaksi tidak
    boleh ditampilkan sebagai berhasil.
-   Untuk MVP, pembuatan reservasi baru memerlukan koneksi ke local
    server agar pemeriksaan inventaris bersifat otoritatif.
-   Client dapat menyimpan draft lokal sebagai pekerjaan sementara,
    tetapi draft tersebut belum mengikat inventaris sampai berhasil
    disimpan ke server.
-   Setelah koneksi kembali, client dapat mengirim draft untuk
    divalidasi ulang.
-   Cloud synchronization dilakukan dari local server, bukan dengan
    menggabungkan salinan inventaris independen dari setiap desktop.

## 13. Non-Functional Requirements

### Consistency

-   Transaksi inventaris atomik.
-   Pencegahan double booking pada level server/database.
-   Update reservation menggunakan version check.
-   Semua waktu operasional mengikuti zona waktu hotel.

### Security

-   RBAC dan permission server-side.
-   Audit trail.
-   Proteksi data pribadi tamu.
-   Pembatasan akses tarif, deposit, dan dokumen identitas.

### Performance

Target awal untuk diuji pada pilot: - Pencarian availability memberi
respons cepat pada ukuran inventaris hotel pilot. - Daftar reservasi
mendukung pagination. - Kalender tidak memuat seluruh data historis
sekaligus. - Update status terlihat pada client LAN lain setelah
transaksi berhasil.

### Reliability

-   Database backup lokal terjadwal.
-   Recovery procedure diuji.
-   Transaksi gagal tidak boleh meninggalkan pengurangan inventaris
    parsial.
-   Log error dan aktivitas operasional tersedia bagi administrator
    berwenang.

## 14. Acceptance Criteria

-   [ ] Pengguna berizin dapat mencari ketersediaan berdasarkan tanggal
    dan jumlah tamu.
-   [ ] Sistem menampilkan inventaris per room type.
-   [ ] Pengguna dapat membuat draft reservasi.
-   [ ] Pengguna berizin dapat mengonfirmasi reservasi.
-   [ ] Konfirmasi selalu memvalidasi ulang inventaris di server.
-   [ ] Dua client yang mencoba mengambil unit terakhir secara bersamaan
    tidak dapat sama-sama berhasil.
-   [ ] Nomor reservasi unik.
-   [ ] Pengguna dapat mengubah reservasi dengan validasi inventaris.
-   [ ] Perubahan gagal tidak merusak reservasi sebelumnya.
-   [ ] Pengguna dapat membatalkan reservasi dengan alasan.
-   [ ] Inventaris dilepas setelah pembatalan berhasil.
-   [ ] Sistem mendukung pencatatan deposit.
-   [ ] Sistem menyediakan daftar arrival dan departure.
-   [ ] Sistem menyimpan status history dan audit trail.
-   [ ] Reservation dapat dibuka dari Front Desk.
-   [ ] Operasional tetap berjalan tanpa internet selama local server
    dan LAN tersedia.
-   [ ] Client tidak mengklaim transaksi berhasil jika local server
    tidak dapat dijangkau.

## 15. Test Scenarios Prioritas

1.  Reservasi satu kamar untuk dua malam.
2.  Dua client memesan unit terakhir pada room type dan tanggal yang
    sama secara bersamaan.
3.  Reservasi dengan tanggal departure sama dengan arrival reservasi
    berikutnya.
4.  Perubahan tanggal yang membutuhkan inventaris tambahan.
5.  Pembatalan reservasi dan pelepasan inventaris.
6.  Reservasi draft yang tidak mengikat inventaris.
7.  Tentative reservation dengan kebijakan hold aktif dan nonaktif.
8.  Kamar Out of Order pada sebagian atau seluruh tanggal menginap.
9.  Reservasi beberapa kamar dalam satu booking.
10. Client kehilangan koneksi ketika mengirim konfirmasi.
11. Request konfirmasi terkirim ulang akibat timeout; sistem tidak boleh
    membuat transaksi ganda.
12. Pengguna tanpa permission mencoba override availability.
13. No-show diproses sesuai grace period.
14. Reservasi diubah setelah room assignment dibuat.

## 16. Risiko dan Mitigasi

  -----------------------------------------------------------------------
  Risiko                              Mitigasi
  ----------------------------------- -----------------------------------
  Double booking                      Validasi atomik di local server dan
                                      concurrency control

  Inventaris salah hitung             Definisikan committed status dan
                                      sellable inventory secara eksplisit

  Request terkirim dua kali           Idempotency key

  Perubahan tanggal gagal             Transactional update; kondisi lama
                                      dipertahankan

  Draft dianggap confirmed            Label status dan aturan inventory
                                      yang jelas

  Konflik antar-client                Server menjadi sumber kebenaran
                                      tunggal

  Data guest berlebihan terbuka       Permission dan data minimization

  Internet putus                      Operasional reservasi tetap
                                      berjalan di LAN
  -----------------------------------------------------------------------

## 17. Pertanyaan Terbuka untuk Hotel Pilot

1.  Apakah hotel menerima reservasi walk-in, telepon, email, corporate,
    dan OTA?
2.  Apakah inventaris ditahan saat status tentative? Berapa lama?
3.  Apakah reservasi selalu dilakukan berdasarkan room type, atau tamu
    dapat memilih nomor kamar?
4.  Apakah satu reservasi dapat berisi beberapa tipe kamar?
5.  Bagaimana kebijakan deposit, guarantee, cancellation, dan no-show?
6.  Apakah tarif berbeda berdasarkan hari, musim, atau segmen pelanggan?
7.  Apakah anak memiliki aturan kapasitas dan tarif tersendiri?
8.  Apakah group booking memerlukan room block dan rooming list pada
    fase pertama?
9.  Apakah hotel membutuhkan cetak reservation confirmation?
10. Sumber reservasi apa saja yang harus tersedia pada MVP?

## 18. Keputusan yang Direkomendasikan untuk MVP

-   Reservation mengikat inventaris pada tingkat room type secara
    default.
-   Room assignment dapat dilakukan kemudian.
-   Draft tidak mengikat inventaris.
-   Confirmed mengikat inventaris.
-   Tentative dapat dikonfigurasi apakah mengikat inventaris.
-   Availability divalidasi ulang saat konfirmasi.
-   Local server menjadi sumber kebenaran tunggal untuk seluruh client
    LAN.
-   Pembayaran online dan OTA integration ditunda.
-   Deposit dicatat manual pada MVP.
-   Cancellation dan no-show wajib memiliki histori.
-   Group reservation dasar dapat masuk MVP jika pilot membutuhkannya;
    room block kompleks ditunda.

------------------------------------------------------------------------

**Dokumen berikutnya:** `PRD-03-Front-Desk-Management.md`

Dokumen tersebut akan merinci workflow operasional receptionist: arrival
board, walk-in, pencarian reservasi, verifikasi tamu, room assignment,
check-in, stay extension, room transfer, checkout, dan handover shift.
