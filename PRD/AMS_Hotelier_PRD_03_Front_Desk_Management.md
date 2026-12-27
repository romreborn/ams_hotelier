# AMS Hotelier --- PRD 03: Front Desk Management

**Dokumen:** Product Requirements Document (PRD)\
**Versi:** 0.1 --- Draft\
**Tanggal:** 26 Desember 2026\
**Status:** Draft untuk review\
**Produk:** AMS Hotelier --- Offline-First Hotel Operations Platform\
**Dependensi:** PRD 01 --- Room Master Management; PRD 02 ---
Reservation Management

------------------------------------------------------------------------

## 1. Ringkasan Produk

Front Desk Management adalah modul operasional utama bagi receptionist
dan tim Front Office. Modul ini menghubungkan reservasi, profil tamu,
room assignment, check-in, aktivitas selama masa inap, check-out, dan
koordinasi dengan housekeeping.

Front Desk menjadi pusat koordinasi status tamu dan kamar. Semua
tindakan transaksi dijalankan melalui local server hotel agar beberapa
workstation dalam jaringan LAN menggunakan sumber data yang sama.

**Prinsip utama:** - Receptionist dapat melihat kondisi kedatangan,
keberangkatan, tamu in-house, dan kesiapan kamar dari satu area kerja. -
Check-in hanya dapat dilakukan setelah validasi reservasi/tamu,
ketersediaan, dan kesiapan kamar sesuai kebijakan hotel. - Check-out
menyelesaikan masa inap dan memicu proses housekeeping; kamar tidak
otomatis dianggap siap dijual. - Semua transaksi penting memiliki audit
trail. - Operasional Front Desk inti tetap berjalan tanpa internet
selama local server dan LAN tersedia.

## 2. Tujuan

1.  Menyediakan satu workspace untuk aktivitas Front Desk harian.
2.  Mempercepat proses kedatangan dan keberangkatan tamu.
3.  Mengurangi kesalahan room assignment dan double allocation.
4.  Menampilkan status reservasi, tamu, dan kamar secara konsisten.
5.  Mengelola perubahan selama masa inap, termasuk extend stay dan room
    transfer.
6.  Mengirimkan perubahan status kamar ke Housekeeping dan departemen
    terkait.
7.  Menyediakan handover shift dan ringkasan aktivitas receptionist.

## 3. Di Luar Cakupan

Tidak termasuk dalam PRD versi awal: - Payment gateway dan card terminal
integration. - Full accounting dan general ledger. - OTA/channel
manager. - Guest mobile application. - Digital key atau smart lock
integration. - Passport/ID OCR otomatis. - E-signature dan digital
registration form kompleks. - Night audit otomatis tingkat lanjut. -
Multi-property front desk dalam satu transaksi.

Pencatatan pembayaran dasar dan deposit dapat menggunakan kemampuan
Finance/Reservation yang tersedia, tetapi settlement kompleks mengikuti
PRD Finance.

## 4. Aktor dan Hak Akses

  -----------------------------------------------------------------------
  Role                                Hak akses Front Desk
  ----------------------------------- -----------------------------------
  Front Office Manager                Melihat dan mengelola seluruh
                                      aktivitas Front Desk

  Receptionist                        Menjalankan arrival, check-in,
                                      guest service, dan checkout sesuai
                                      permission

  Night Auditor                       Menjalankan proses akhir hari dan
                                      pemeriksaan transaksi sesuai
                                      permission

  Cashier                             Mencatat pembayaran dan
                                      menyelesaikan transaksi kas sesuai
                                      permission

  Hotel Manager / GM                  Melihat dashboard dan laporan;
                                      approval untuk tindakan tertentu

  Housekeeping Manager                Melihat informasi kamar dan tugas
                                      yang relevan

  Security                            Melihat informasi kedatangan
                                      tertentu jika diizinkan

  Auditor                             Read-only untuk histori dan laporan

  System Administrator                Mengelola konfigurasi teknis; tidak
                                      otomatis memperoleh hak transaksi
                                      bisnis
  -----------------------------------------------------------------------

Permission minimum: - `frontdesk.dashboard.view` -
`frontdesk.arrivals.view` - `frontdesk.departures.view` -
`frontdesk.guest.search` - `frontdesk.guest.create` -
`frontdesk.checkin` - `frontdesk.checkout` - `frontdesk.room.assign` -
`frontdesk.room.transfer` - `frontdesk.stay.extend` -
`frontdesk.billing.view` - `frontdesk.payment.record` -
`frontdesk.override_room_readiness` - `frontdesk.override_rate` -
`frontdesk.shift.open` - `frontdesk.shift.close` -
`frontdesk.handover.create`

Permission untuk override harus dibatasi, dapat memerlukan approval,
wajib memiliki alasan, dan dicatat pada audit trail.

## 5. Front Desk Workspace

### 5.1 Dashboard / Front Desk Overview

Menampilkan ringkasan operasional: - Expected arrivals hari ini. -
Checked-in arrivals. - Expected departures. - Departures completed. -
In-house guests. - Available and ready rooms. - Vacant dirty rooms. -
Rooms under inspection. - Out of Order / Out of Service rooms. - Pending
guest requests (jika modul terkait tersedia).

Dashboard harus menampilkan waktu pembaruan terakhir dan indikator
koneksi ke local server.

### 5.2 Arrival Board

Daftar tamu yang dijadwalkan tiba: - Reservation number. - Guest name. -
Arrival date. - Departure date. - Jumlah tamu. - Room type. - Assigned
room (jika sudah ada). - Reservation status. - Deposit/guarantee
status. - Room readiness. - Special request/VIP indicator sesuai
permission.

Aksi: - Open reservation. - Search/create guest profile. - Verify guest
details. - Assign room. - Record deposit/payment. - Start check-in.

Filter: - Belum tiba. - Sudah check-in. - Belum ada room assignment. -
Kamar belum siap. - VIP. - Room type.

### 5.3 Departure Board

Daftar tamu yang dijadwalkan checkout: - Room number. - Guest name. -
Departure date. - Folio/balance indicator. - Checkout status. - Special
notes.

Aksi: - Open guest stay. - Review folio. - Record payment/settlement. -
Checkout. - Print/export receipt bila tersedia.

### 5.4 In-House Board

Daftar tamu yang sedang menginap: - Guest name. - Room number. -
Arrival/departure. - Number of occupants. - Stay status. - Outstanding
balance indicator sesuai permission. - Special requests. - Shortcut ke
guest folio dan room transfer.

## 6. Fitur Fungsional

### FD-01 --- Front Desk Dashboard

-   Menampilkan ringkasan arrival, departure, in-house, dan room
    readiness.
-   Data diperbarui melalui API local server dan event realtime LAN.
-   Jika koneksi terputus, UI menampilkan data terakhir beserta waktu
    pembaruan; aksi tulis dinonaktifkan sampai koneksi pulih.
-   Angka dashboard harus dapat ditelusuri ke daftar transaksi terkait.

### FD-02 --- Guest Search

Pencarian tamu berdasarkan: - Nama. - Reservation number. - Nomor
telepon/email jika diizinkan. - Nomor kamar untuk tamu in-house. -
Identitas lain sesuai kebijakan hotel dan permission.

Hasil pencarian menampilkan informasi minimum yang diperlukan. Data
sensitif seperti nomor dokumen identitas harus dimasking dan dibatasi.

### FD-03 --- Guest Registration

-   Receptionist dapat memilih guest profile yang sudah ada atau membuat
    profil baru.
-   Sistem memberi peringatan jika ada kemungkinan profil duplikat.
-   Data minimum mengikuti kebijakan hotel, misalnya nama, kontak, dan
    informasi identitas yang diwajibkan.
-   Persetujuan/pemberitahuan pemrosesan data pribadi mengikuti prosedur
    hotel.
-   Perubahan profil dicatat dalam histori.

### FD-04 --- Walk-in

Alur walk-in: 1. Pilih Walk-in. 2. Masukkan tanggal menginap dan jumlah
tamu. 3. Cari ketersediaan. 4. Pilih room type dan kamar yang siap. 5.
Cari atau buat guest profile. 6. Masukkan rate dan deposit sesuai
permission. 7. Review detail. 8. Buat reservasi dan lanjutkan check-in.

Walk-in tetap harus melalui validasi inventaris di local server.
Pengguna tidak boleh melewati pemeriksaan ketersediaan hanya karena tamu
hadir secara fisik.

### FD-05 --- Pre-arrival Preparation

-   Menampilkan daftar expected arrivals.
-   Menandai reservasi yang belum memiliki room assignment.
-   Menampilkan kebutuhan khusus dan kesiapan kamar.
-   Mendukung pre-assignment kamar.
-   Menampilkan alert jika kamar belum clean/inspected atau sedang
    maintenance.
-   Perubahan pre-assignment tidak boleh menyebabkan konflik reservasi.

### FD-06 --- Room Assignment

-   Menampilkan kamar yang sesuai dengan room type, kapasitas, dan
    tanggal.
-   Menyaring kamar nonaktif, out of order, atau tidak dapat dijual.
-   Menampilkan occupancy, housekeeping, dan maintenance status secara
    terpisah.
-   Mencegah dua reservasi menguasai kamar yang sama pada periode
    bertabrakan.
-   Menyimpan siapa yang melakukan assignment dan kapan.
-   Mendukung reassignment dengan alasan dan audit trail.

**Room readiness policy:** secara default, kamar harus
`Vacant + Clean + Inspected + Normal` sebelum check-in. Hotel dapat
mengonfigurasi apakah inspeksi supervisor wajib. Override hanya untuk
role berwenang, memerlukan alasan, dan dapat memerlukan approval.

### FD-07 --- Check-in

Informasi yang diperiksa: - Reservasi valid dan belum
dibatalkan/no-show. - Tanggal kedatangan sesuai atau early check-in
diizinkan. - Identitas dan data tamu telah diverifikasi sesuai
kebijakan. - Jumlah tamu tidak melebihi kapasitas atau aturan extra
bed. - Kamar telah di-assign dan memenuhi room readiness policy. -
Deposit/guarantee terpenuhi atau override disetujui sesuai kebijakan.

Aksi check-in: 1. Buka reservasi atau walk-in. 2. Verifikasi data tamu.
3. Konfirmasi jumlah penghuni. 4. Pastikan room assignment. 5. Review
deposit/guarantee dan estimasi tagihan. 6. Konfirmasi check-in. 7.
Sistem mengubah reservation/stay status menjadi checked-in/in-house. 8.
Sistem mengubah occupancy kamar menjadi occupied. 9. Sistem mencatat
waktu, receptionist, dan kamar. 10. Dashboard dan client LAN lain
menerima pembaruan.

Check-in harus atomik. Jika salah satu validasi gagal, tidak boleh ada
perubahan parsial pada reservasi, stay, atau status kamar.

### FD-08 --- Stay Management

Untuk tamu in-house: - Melihat detail masa inap. - Memperbarui jumlah
penghuni sesuai aturan. - Menambah catatan operasional. - Melihat
special request. - Melihat ringkasan folio sesuai permission. -
Mengajukan extend stay. - Melakukan room transfer. - Mencatat guest
complaint/request jika modul Guest Relations belum tersedia.

### FD-09 --- Extend Stay

Alur: 1. Buka in-house guest. 2. Pilih Extend Stay. 3. Masukkan
departure date baru. 4. Sistem memeriksa ketersediaan kamar untuk malam
tambahan. 5. Sistem menghitung perubahan tarif/estimasi tagihan. 6.
Pengguna meninjau perubahan. 7. Pengguna mengonfirmasi. 8. Server
menyimpan perubahan secara transaksional. 9. Sistem memperbarui
reservation/stay dan inventory commitment. 10. Jika kamar tidak
tersedia, tampilkan alternatif room transfer atau tanggal lain.

Perubahan tidak boleh disimpan sebagian. Jika inventaris malam tambahan
tidak tersedia, masa inap lama tetap berlaku.

### FD-10 --- Room Transfer

Alur: 1. Pilih tamu in-house. 2. Pilih Room Transfer. 3. Tampilkan kamar
alternatif yang memenuhi syarat. 4. Periksa room type, kapasitas,
readiness, dan konflik inventaris. 5. Catat alasan transfer. 6.
Konfirmasi oleh pengguna berwenang. 7. Simpan assignment lama sebagai
histori. 8. Aktifkan assignment baru. 9. Perbarui status kamar lama dan
baru. 10. Buat housekeeping task untuk kamar lama bila diperlukan.

Sistem harus mencegah tamu memiliki dua kamar aktif secara tidak
sengaja, kecuali konfigurasi multi-room stay secara eksplisit
mendukungnya.

### FD-11 --- Checkout

Pemeriksaan sebelum checkout: - Identitas stay dan kamar. - Folio dan
outstanding balance. - Additional charges yang belum diposting. -
Deposit/refund sesuai kebijakan. - Konfirmasi checkout dari pengguna.

Alur: 1. Buka guest stay. 2. Review folio dan biaya. 3. Catat settlement
atau outstanding balance sesuai policy. 4. Konfirmasi checkout. 5.
Sistem menutup stay. 6. Sistem mengubah occupancy menjadi vacant. 7.
Sistem mengubah housekeeping menjadi dirty. 8. Sistem membuat
housekeeping task otomatis. 9. Sistem melepas room assignment untuk
periode setelah checkout. 10. Departure board dan dashboard diperbarui.

**Penting:** checkout tidak menjadikan kamar langsung available/ready.
Kamar harus melewati cleaning dan inspection sesuai workflow
Housekeeping.

Jika ada outstanding balance, sistem mengikuti kebijakan hotel: blok
checkout, minta approval, atau izinkan checkout dengan status tagihan
belum lunas. Semua override wajib tercatat.

### FD-12 --- Early Check-in / Late Checkout

-   Early check-in memerlukan pemeriksaan tanggal, ketersediaan, dan
    kesiapan kamar.
-   Late checkout memeriksa konflik dengan reservasi berikutnya.
-   Biaya tambahan dapat dicatat sesuai rate policy.
-   Approval dapat diwajibkan berdasarkan jam atau nilai biaya.
-   Seluruh perubahan waktu dan biaya masuk audit trail.

### FD-13 --- Payment and Folio Shortcut

Front Desk dapat: - Melihat ringkasan folio sesuai permission. -
Mengarahkan transaksi ke cashier. - Mencatat pembayaran dasar jika
permission diberikan. - Melihat deposit dan outstanding balance. -
Mencetak atau mengekspor bukti transaksi jika modul Finance mendukung.

Front Desk tidak boleh mengubah transaksi keuangan yang sudah settled
tanpa prosedur reversal/adjustment yang diaudit.

### FD-14 --- Shift Management and Handover

-   Open shift oleh receptionist/cashier sesuai role.
-   Catat user, waktu mulai, dan workstation.
-   Ringkasan transaksi selama shift.
-   Outstanding arrival/departure.
-   Pending guest issue.
-   Pending payment/approval.
-   Catatan untuk shift berikutnya.
-   Close shift dengan konfirmasi.
-   Selisih kas, jika ada, dicatat dan tidak dihapus.
-   Handover history dapat dilihat oleh supervisor.

### FD-15 --- Printing and Documents

Dokumen yang dapat disiapkan: - Registration form. - Check-in
confirmation. - Guest folio summary. - Payment receipt (bergantung modul
Finance). - Reservation confirmation. - Handover report.

Template harus dapat dikonfigurasi sesuai identitas hotel. Pencetakan
harus tetap dapat dilakukan di jaringan lokal tanpa internet.

### FD-16 --- Audit and Activity History

Catat: - Check-in dan checkout. - Room assignment dan reassignment. -
Extend stay. - Room transfer. - Perubahan guest data. - Override room
readiness. - Override deposit/payment policy. - Shift open/close. -
Handover. - Pengguna, workstation, waktu server, nilai sebelum/sesudah,
dan alasan.

## 7. Aturan Bisnis

1.  Check-in hanya dapat dilakukan untuk reservasi yang valid atau
    walk-in yang berhasil dibuat.
2.  Kamar harus memenuhi room readiness policy.
3.  Kamar tidak boleh dialokasikan ke dua stay yang overlap.
4.  Validasi final dilakukan di local server dalam transaksi database.
5.  Occupancy menjadi `Occupied` hanya setelah check-in berhasil.
6.  Occupancy menjadi `Vacant` setelah checkout berhasil.
7.  Housekeeping menjadi `Dirty` setelah checkout.
8.  Kamar tidak dianggap siap dijual sampai housekeeping dan inspection
    selesai sesuai policy.
9.  Extend stay harus memvalidasi inventaris seluruh malam tambahan.
10. Room transfer harus memvalidasi kamar baru sebelum assignment lama
    dilepas.
11. Semua override harus memerlukan permission dan alasan.
12. Check-in/checkout tidak boleh meninggalkan status parsial jika
    transaksi gagal.
13. Semua waktu transaksi menggunakan waktu server dan zona waktu hotel
    untuk tampilan.
14. Jika local server tidak dapat dijangkau, transaksi tidak boleh
    dinyatakan berhasil.

## 8. User Flow

### 8.1 Arrival Board to Check-in

``` mermaid
flowchart TD
    A["Open Front Desk"] --> B["Arrival Board"]
    B --> C["Select Guest / Reservation"]
    C --> D["Verify Reservation and Guest"]
    D --> E["Check Deposit / Guarantee"]
    E --> F["Review Room Assignment"]
    F --> G{"Room Ready?"}
    G -->|No| H["Show Alternative / Wait"]
    H --> F
    G -->|Yes| I["Confirm Check-in"]
    I --> J["Server Validates All Conditions"]
    J --> K{"Validation Passed?"}
    K -->|No| L["Show Error / Resolve Issue"]
    L --> F
    K -->|Yes| M["Commit Check-in"]
    M --> N["Stay In-house; Room Occupied"]
    N --> O["Update LAN Clients"]
```

### 8.2 Walk-in to Check-in

``` mermaid
flowchart TD
    A["Select Walk-in"] --> B["Enter Stay Dates and Guest Count"]
    B --> C["Search Availability"]
    C --> D{"Available Room?"}
    D -->|No| E["Offer Alternative"]
    E --> B
    D -->|Yes| F["Select Room"]
    F --> G["Find / Create Guest Profile"]
    G --> H["Verify Guest Details"]
    H --> I["Review Rate and Deposit"]
    I --> J["Create Reservation"]
    J --> K["Run Check-in Validation"]
    K --> L["Confirm Check-in"]
    L --> M["Stay In-house"]
```

### 8.3 Extend Stay

``` mermaid
flowchart TD
    A["Open In-house Stay"] --> B["Select Extend Stay"]
    B --> C["Enter New Departure Date"]
    C --> D["Check Inventory"]
    D --> E{"Available?"}
    E -->|No| F["Offer Alternatives / Room Transfer"]
    F --> C
    E -->|Yes| G["Recalculate Rate and Charges"]
    G --> H["Review and Confirm"]
    H --> I["Commit Extension Transaction"]
    I --> J["Update Stay and Reservation"]
```

### 8.4 Room Transfer

``` mermaid
flowchart TD
    A["Open In-house Stay"] --> B["Select Room Transfer"]
    B --> C["Choose Alternative Room"]
    C --> D["Validate Readiness and Inventory"]
    D --> E{"Valid?"}
    E -->|No| F["Show Reason and Alternatives"]
    F --> C
    E -->|Yes| G["Enter Transfer Reason"]
    G --> H["Confirm Transfer"]
    H --> I["Save New Assignment and History"]
    I --> J["Update Room Statuses"]
    J --> K["Create Housekeeping Task if Needed"]
```

### 8.5 Checkout

``` mermaid
flowchart TD
    A["Open Departure / In-house Stay"] --> B["Review Folio"]
    B --> C["Resolve Payment Policy"]
    C --> D["Confirm Checkout"]
    D --> E["Server Validates Stay"]
    E --> F["Close Stay and Release Assignment"]
    F --> G["Occupancy: Vacant"]
    G --> H["Housekeeping: Dirty"]
    H --> I["Create Housekeeping Task"]
    I --> J["Notify Front Desk and Housekeeping"]
```

## 9. UI / Screen Requirements

### 9.1 Front Desk Dashboard

-   KPI cards: arrivals, departures, in-house, ready rooms.
-   Alerts: rooms not ready, pending check-in, overdue checkout.
-   Recent activity.
-   Local server connection indicator.
-   Last data refresh time.

### 9.2 Arrival Board

Kolom minimum: - Guest. - Reservation Number. - Arrival / Departure. -
Guest Count. - Room Type. - Assigned Room. - Deposit Status. - Room
Readiness. - Status. - Action.

### 9.3 Departure Board

Kolom minimum: - Room. - Guest. - Departure. - Folio Status. -
Outstanding Balance Indicator. - Checkout Status. - Action.

### 9.4 In-house Board

Kolom minimum: - Room. - Guest. - Arrival. - Departure. - Guest Count. -
Stay Status. - Notes / Alerts. - Action.

### 9.5 Check-in / Checkout Workspace

-   Step-based form.
-   Clear validation messages.
-   Guest and reservation summary.
-   Room readiness indicator.
-   Deposit/folio summary.
-   Confirmation step for irreversible actions.
-   Prevent duplicate submission while request is pending.

### 9.6 Shift and Handover

-   Current shift information.
-   Transaction summary.
-   Pending issues.
-   Handover notes.
-   Open/close shift actions.
-   Printable/exportable handover report.

## 10. Data Model Awal

Entitas konseptual: - `guest_stays` - `stay_room_assignments` -
`frontdesk_shifts` - `frontdesk_handover_notes` -
`audit_logs` (generik, `module = 'FRONTDESK'`) - `guest_registration_records` (sesuai
kebijakan privasi) - `checkout_records`

Data check-in harus mengacu pada reservation yang relevan atau walk-in
reservation yang dibuat terlebih dahulu. Hindari menyimpan salinan
status yang saling bertentangan antara Reservation dan Front Desk.

### Contoh field `guest_stays`

-   `id`
-   `reservation_id`
-   `primary_guest_id`
-   `stay_status`
-   `actual_checkin_at`
-   `actual_checkout_at`
-   `expected_departure_date`
-   `created_by`
-   `checked_in_by`
-   `checked_out_by`
-   `version`
-   `created_at`
-   `updated_at`

### Contoh field `stay_room_assignments`

-   `id`
-   `stay_id`
-   `room_id`
-   `assigned_from`
-   `assigned_until`
-   `assignment_status`
-   `assigned_by`
-   `released_at`
-   `release_reason`

`stay_room_assignments` adalah satu-satunya sumber room assignment,
termasuk pre-assignment sebelum check-in. Saat pre-assignment,
`guest_stays` dibuat dengan status `EXPECTED`.

Skema final harus ditinjau bersama database design dan PRD Reservation
agar tidak terjadi duplikasi data.

## 11. API Requirements (Draft)

Endpoint konseptual: - `GET /api/v1/frontdesk/dashboard` -
`GET /api/v1/frontdesk/arrivals` - `GET /api/v1/frontdesk/departures` -
`GET /api/v1/frontdesk/in-house` - `GET /api/v1/guests/search` -
`POST /api/v1/guests` - `POST /api/v1/frontdesk/walk-ins` -
`POST /api/v1/stays/{id}/check-in` -
`POST /api/v1/stays/{id}/check-out` - `POST /api/v1/stays/{id}/extend` -
`POST /api/v1/stays/{id}/room-transfer` -
`POST /api/v1/frontdesk/shifts/open` -
`POST /api/v1/frontdesk/shifts/{id}/handover` -
`POST /api/v1/frontdesk/shifts/{id}/close`

Persyaratan: - Validasi permission dilakukan di server. - Check-in,
checkout, extend, dan transfer menggunakan transaksi atomik. -
Idempotency key untuk aksi yang dapat terkirim ulang. - Version check
untuk perubahan stay. - Error code konsisten: room_not_ready,
inventory_conflict, stay_not_active, payment_policy_block,
permission_denied, validation_error. - Jangan mengembalikan data pribadi
yang tidak dibutuhkan oleh role.

## 12. Offline, LAN, dan Reliability

-   Front Desk menggunakan local server sebagai sumber data utama.
-   Dashboard dan status dapat diperbarui realtime melalui LAN.
-   Internet tidak diperlukan untuk check-in, checkout, room transfer,
    atau extend stay selama local server dan LAN tersedia.
-   Jika local server tidak tersedia, aksi transaksi harus dihentikan
    dan UI menampilkan status koneksi.
-   Jangan menyimpan transaksi check-in/checkout secara independen di
    SQLite client lalu menganggapnya final; transaksi tersebut
    membutuhkan validasi inventaris dan stay terpusat.
-   Draft catatan non-kritis dapat disimpan lokal jika dirancang aman,
    tetapi harus ditandai belum tersinkronisasi.
-   Setelah server kembali, client memuat ulang status authoritative
    sebelum transaksi dilanjutkan.

## 13. Non-Functional Requirements

### Consistency

-   Check-in dan checkout atomik.
-   Tidak ada dua stay aktif yang menempati kamar yang sama secara tidak
    sengaja.
-   Perubahan status kamar disinkronkan ke client LAN.
-   Audit trail untuk aksi kritis.

### Security and Privacy

-   RBAC server-side.
-   Masking dokumen identitas.
-   Akses data tamu berdasarkan kebutuhan tugas.
-   Session timeout dan workstation security.
-   Audit akses dan perubahan data sensitif.

### Performance

Target pilot yang perlu diuji: - Arrival/departure board dapat dibuka
dengan cepat pada volume hotel pilot. - Perubahan transaksi tampil pada
client lain dalam beberapa detik melalui LAN. - Tabel mendukung
pagination dan filter server-side.

### Reliability

-   Backup database lokal.
-   Recovery test.
-   Logging transaksi dan error.
-   UI membedakan status tersimpan, sedang diproses, gagal, dan koneksi
    terputus.

## 14. Acceptance Criteria

-   [ ] Front Desk dashboard menampilkan arrival, departure, in-house,
    dan room readiness.
-   [ ] Receptionist dapat mencari guest dan reservation.
-   [ ] Receptionist dapat membuat walk-in melalui availability
    validation.
-   [ ] Room assignment memeriksa room type, kapasitas, readiness, dan
    konflik.
-   [ ] Check-in mengubah stay menjadi in-house dan occupancy menjadi
    occupied.
-   [ ] Check-in gagal tidak meninggalkan perubahan parsial.
-   [ ] Extend stay memvalidasi seluruh malam tambahan.
-   [ ] Room transfer menyimpan assignment history dan memvalidasi kamar
    tujuan.
-   [ ] Checkout menutup stay dan mengubah occupancy menjadi vacant.
-   [ ] Checkout mengubah housekeeping menjadi dirty dan membuat task.
-   [ ] Kamar tidak langsung menjadi ready setelah checkout.
-   [ ] Shift dapat dibuka, diserahterimakan, dan ditutup sesuai
    permission.
-   [ ] Override membutuhkan permission dan alasan.
-   [ ] Audit trail tersedia untuk semua tindakan kritis.
-   [ ] Dua client LAN melihat perubahan setelah transaksi berhasil.
-   [ ] Operasional inti berjalan tanpa internet selama local server dan
    LAN tersedia.
-   [ ] Client tidak mengklaim transaksi berhasil jika local server
    tidak dapat dijangkau.

## 15. Test Scenarios Prioritas

1.  Check-in reservasi confirmed dengan kamar inspected.
2.  Check-in ditolak karena kamar dirty.
3.  Check-in ditolak karena kamar out of order.
4.  Dua receptionist mencoba check-in/assign kamar yang sama secara
    bersamaan.
5.  Walk-in pada inventaris terakhir.
6.  Extend stay ketika malam tambahan tersedia.
7.  Extend stay ketika malam tambahan tidak tersedia.
8.  Room transfer ke kamar yang belum inspected.
9.  Room transfer ke kamar yang sudah dipesan.
10. Checkout dengan saldo lunas.
11. Checkout dengan outstanding balance dan policy yang mengizinkan
    override.
12. Checkout menghasilkan housekeeping task tepat satu kali meskipun
    request dikirim ulang.
13. Client kehilangan koneksi ketika check-in atau checkout dikirim.
14. Shift ditutup ketika masih ada handover item yang belum
    diselesaikan.
15. User tanpa permission mencoba melakukan override.

## 16. Risiko dan Mitigasi

  -----------------------------------------------------------------------
  Risiko                              Mitigasi
  ----------------------------------- -----------------------------------
  Check-in ke kamar belum siap        Readiness policy dan server-side
                                      validation

  Double assignment                   Transaction dan concurrency control

  Checkout tanpa penyelesaian tagihan Configurable payment policy dan
                                      approval

  Room status tidak sinkron           Satu sumber data dan event LAN

  Task housekeeping ganda             Idempotent event/task generation

  Data tamu terlalu terbuka           RBAC, masking, audit

  Internet terputus                   Operasi lokal melalui LAN

  Local server mati                   UPS, backup, monitoring, recovery
                                      plan
  -----------------------------------------------------------------------

## 17. Pertanyaan Terbuka untuk Hotel Pilot

1.  Apakah hotel mengizinkan early check-in tanpa biaya?
2.  Bagaimana kebijakan late checkout dan biaya tambahannya?
3.  Apakah supervisor wajib menyetujui room readiness override?
4.  Apakah pembayaran harus lunas sebelum checkout?
5.  Apakah satu tamu dapat memiliki beberapa kamar dalam satu stay?
6.  Apakah identitas semua penghuni harus dicatat?
7.  Apakah registration form harus dicetak dan ditandatangani?
8.  Apakah receptionist dapat mengubah tarif atau hanya supervisor?
9.  Apakah hotel menggunakan cashier shift terpisah dari receptionist
    shift?
10. Apakah handover perlu mencakup cash balance dan pending guest
    issues?

## 18. Keputusan yang Direkomendasikan untuk MVP

-   Front Desk memiliki Arrival Board, Departure Board, dan In-house
    Board.
-   Walk-in dibuat sebagai reservation terlebih dahulu.
-   Room readiness default mensyaratkan Vacant, Clean, Inspected, dan
    Normal.
-   Check-in dan checkout dilakukan melalui transaksi atomik di local
    server.
-   Extend stay dan room transfer menjadi workflow tersendiri.
-   Checkout otomatis membuat housekeeping task dan mengubah
    housekeeping status menjadi Dirty.
-   Payment policy dapat dikonfigurasi per hotel.
-   Shift handover dasar masuk MVP jika diperlukan oleh hotel pilot.
-   Seluruh override dan tindakan kritis masuk audit trail.

------------------------------------------------------------------------

**Dokumen berikutnya:** `PRD-04-Housekeeping-Management.md`

Dokumen tersebut akan merinci task generation dari checkout, assignment
petugas, cleaning checklist, room inspection, linen/amenities,
discrepancy, lost and found, serta sinkronisasi room readiness ke Front
Desk.
