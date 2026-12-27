# AMS Hotelier --- PRD 04: Housekeeping Management

**Dokumen:** Product Requirements Document (PRD)\
**Versi:** 0.1 --- Draft\
**Tanggal:** 26 Desember 2026\
**Status:** Draft untuk review\
**Produk:** AMS Hotelier --- Offline-First Hotel Operations Platform\
**Dependensi:** PRD 01 --- Room Master Management; PRD 02 ---
Reservation Management; PRD 03 --- Front Desk Management

------------------------------------------------------------------------

## 1. Ringkasan Produk

Housekeeping Management mengelola kebersihan, kesiapan, dan kondisi
kamar serta area hotel yang menjadi tanggung jawab departemen
Housekeeping. Modul ini menerima pekerjaan dari aktivitas Front Desk,
terutama setelah checkout, dan mengembalikan informasi kesiapan kamar
kepada Front Desk.

Alur utama kamar:

`Vacant Dirty → Cleaning → Clean → Inspection → Inspected / Ready`

Jika inspeksi gagal, kamar dikembalikan ke proses cleaning atau
re-cleaning. Jika ditemukan kerusakan, petugas dapat membuat laporan
untuk Engineering. Status maintenance tetap dipisahkan dari status
housekeeping.

AMS Hotelier menggunakan satu local server per hotel. Petugas dan
supervisor mengakses sistem melalui desktop client di LAN. Operasional
housekeeping inti tidak membutuhkan internet selama local server dan
jaringan lokal tersedia.

**Prinsip utama:** - Setiap tugas memiliki kamar/area, jenis pekerjaan,
prioritas, status, dan penanggung jawab. - Task yang dibuat dari
checkout harus idempotent agar tidak tercipta ganda. - Status
housekeeping tidak boleh disamakan dengan occupancy atau maintenance. -
Kamar hanya dinyatakan siap setelah checklist dan inspeksi sesuai
kebijakan hotel. - Semua perubahan status dan hasil inspeksi memiliki
histori.

## 2. Tujuan

1.  Mengubah checkout dan permintaan operasional menjadi housekeeping
    task.
2.  Membagi pekerjaan berdasarkan lantai, area, shift, dan kapasitas
    petugas.
3.  Memantau progres cleaning secara realtime melalui LAN.
4.  Menstandarkan kualitas kebersihan dengan checklist.
5.  Mengharuskan inspeksi supervisor untuk kamar yang memerlukan
    approval.
6.  Mengelola re-cleaning, room discrepancy, lost and found, dan laporan
    kerusakan.
7.  Menyediakan pengukuran produktivitas dan waktu penyelesaian
    pekerjaan.

## 3. Di Luar Cakupan

Tidak termasuk dalam PRD awal: - Payroll dan perhitungan gaji. -
Attendance biometrik. - Laundry plant management yang kompleks. -
Inventory procurement penuh. - Asset maintenance dan preventive
maintenance penuh. - Mobile application native khusus petugas. -
Integrasi IoT untuk sensor kamar. - AI task assignment dan predictive
staffing.

Fitur tersebut dapat dikembangkan setelah workflow housekeeping dasar
stabil. Untuk MVP, petugas dapat menggunakan desktop workstation bersama
di area departemen atau perangkat client yang terhubung ke LAN.

## 4. Aktor dan Hak Akses

  -----------------------------------------------------------------------
  Role                                Hak akses
  ----------------------------------- -----------------------------------
  Executive Housekeeper /             Melihat seluruh tugas, mengatur
  Housekeeping Manager                jadwal, assignment, checklist, dan
                                      laporan

  Housekeeping Supervisor             Assign/reassign tugas, melakukan
                                      inspeksi, mengembalikan tugas

  Room Attendant                      Melihat dan mengerjakan tugas yang
                                      ditugaskan

  Public Area Attendant               Mengerjakan tugas area publik yang
                                      ditugaskan

  Linen / Laundry Staff               Memperbarui proses linen sesuai
                                      permission

  Front Office Manager                Melihat status kesiapan kamar

  Receptionist                        Melihat room readiness; tidak
                                      mengubah hasil cleaning

  Engineering Staff                   Melihat laporan kerusakan yang
                                      ditugaskan

  Hotel Manager / GM                  Melihat dashboard dan laporan

  Auditor                             Read-only terhadap histori dan
                                      laporan
  -----------------------------------------------------------------------

Permission minimum: - `housekeeping.dashboard.view` -
`housekeeping.task.view` - `housekeeping.task.create` -
`housekeeping.task.assign` - `housekeeping.task.start` -
`housekeeping.task.complete` - `housekeeping.task.reassign` -
`housekeeping.checklist.submit` - `housekeeping.inspection.perform` -
`housekeeping.inspection.approve` - `housekeeping.inspection.reject` -
`housekeeping.discrepancy.report` - `housekeeping.lost_found.manage` -
`housekeeping.report.view` - `housekeeping.override_status`

Hak akses harus diperiksa di server. Staff hanya boleh memperbarui tugas
yang menjadi tanggung jawabnya, kecuali supervisor memiliki izin lebih
luas.

## 5. Terminologi dan Status

### 5.1 Housekeeping status

Status yang disarankan: - `DIRTY` --- perlu dibersihkan. - `ASSIGNED`
--- tugas telah ditugaskan. - `CLEANING` --- sedang dibersihkan. -
`CLEAN` --- petugas menyatakan pekerjaan selesai. - `INSPECTION_PENDING`
--- menunggu pemeriksaan jika inspeksi diwajibkan. - `INSPECTED` ---
lolos inspeksi. - `RE_CLEAN_REQUIRED` --- harus dibersihkan ulang. -
`ON_HOLD` --- pekerjaan ditahan dengan alasan.

Status `READY` sebaiknya merupakan hasil gabungan, bukan status yang
dapat dipilih sembarang: kamar harus vacant, housekeeping
inspected/approved sesuai policy, dan maintenance normal.

### 5.2 Dimensi status terpisah

  Dimensi        Contoh
  -------------- --------------------------------------
  Occupancy      Vacant, Occupied
  Housekeeping   Dirty, Cleaning, Clean, Inspected
  Maintenance    Normal, Out of Service, Out of Order

Housekeeping tidak boleh mengubah occupancy menjadi vacant atau
occupied. Status tersebut dikelola Front Desk melalui check-in dan
checkout. Housekeeping dapat melaporkan kondisi teknis, tetapi perubahan
maintenance resmi mengikuti permission/workflow Engineering.

### 5.3 Jenis task

-   Checkout cleaning.
-   Stayover cleaning.
-   Turndown service.
-   Deep cleaning.
-   Spot cleaning.
-   Public area cleaning.
-   Re-cleaning.
-   Special request.
-   Room setup / amenities replenishment.
-   Inspection-only task.

## 6. Fitur Fungsional

### HK-01 --- Housekeeping Dashboard

Menampilkan: - Total task hari ini. - Unassigned tasks. - Assigned
tasks. - In-progress tasks. - Pending inspection. - Completed tasks. -
Re-clean required. - Overdue tasks. - Room readiness summary. - Workload
per attendant. - Filter berdasarkan gedung, lantai, shift, dan jenis
task.

Dashboard menampilkan waktu pembaruan terakhir dan status koneksi ke
local server.

### HK-02 --- Automatic Task Generation

Sistem membuat task otomatis dari event operasional, misalnya: -
Checkout berhasil → checkout cleaning task. - Stayover schedule →
stayover cleaning task jika hotel mengaktifkan jadwal. - Guest request →
task khusus. - Supervisor reject inspection → re-clean task atau task
dibuka kembali.

Persyaratan: - Event memiliki unique identifier. - Task generation
bersifat idempotent. - Retry event tidak boleh membuat task duplikat. -
Task menyimpan sumber pemicu, misalnya checkout record atau guest
request. - Kegagalan pembuatan task harus dicatat dan dapat diproses
ulang oleh administrator.

### HK-03 --- Task Management

Setiap task minimal memiliki: - Task number. - Task type. - Room/area. -
Priority. - Due time atau target completion. - Assigned attendant. -
Shift. - Status. - Checklist template. - Source reference. - Notes. -
Created by / created at. - Started at / completed at.

Task dapat dibuat otomatis atau manual oleh pengguna berizin.

### HK-04 --- Task Assignment

Supervisor dapat: - Assign satu atau beberapa task kepada petugas. -
Memilih petugas berdasarkan shift, area, dan workload. - Reassign task
dengan alasan. - Menetapkan prioritas. - Menetapkan target
penyelesaian. - Melihat task yang belum memiliki petugas.

MVP dapat menggunakan assignment manual. Rekomendasi otomatis
berdasarkan workload dapat ditambahkan kemudian.

### HK-05 --- Attendant Task Board

Petugas dapat melihat: - Tugas saya. - Urutan prioritas. - Lokasi
kamar/area. - Jenis pekerjaan. - Checklist. - Target waktu. - Catatan
khusus. - Status tugas.

Petugas dapat memulai tugas, menyimpan progres yang didukung workflow,
menyelesaikan checklist, dan mengirim hasil untuk inspeksi.

### HK-06 --- Cleaning Checklist

Checklist dapat dikonfigurasi berdasarkan jenis kamar dan task. Contoh
kategori: - Bedroom. - Bathroom. - Linen and bed setup. - Amenities. -
Floor and surfaces. - Waste disposal. - Minibar (jika menjadi tanggung
jawab housekeeping). - Final room presentation.

Setiap item dapat memiliki: - Nama pemeriksaan. - Wajib/tidak wajib. -
Hasil pass/fail/not applicable. - Catatan. - Bukti foto opsional pada
fase berikutnya.

Task tidak dapat diselesaikan jika item wajib belum dijawab.

### HK-07 --- Room Inspection

Supervisor dapat: - Melihat daftar kamar menunggu inspeksi. - Membuka
checklist hasil petugas. - Memeriksa kamar. - Menandai pass atau fail. -
Menambahkan catatan. - Meminta re-cleaning. - Mencatat waktu dan
identitas inspector.

Jika inspeksi diwajibkan, status `CLEAN` belum cukup untuk membuat kamar
siap dijual. Hanya hasil inspeksi yang lolos yang mengubah housekeeping
status menjadi `INSPECTED`.

### HK-08 --- Re-cleaning

-   Supervisor dapat menolak hasil inspeksi.
-   Alasan penolakan wajib dicatat.
-   Task kembali ke petugas atau antrean supervisor.
-   Riwayat inspeksi sebelumnya tidak dihapus.
-   Setelah re-cleaning, task harus menjalani inspeksi ulang jika policy
    mewajibkan.

### HK-09 --- Room Discrepancy

Petugas dapat melaporkan ketidaksesuaian, misalnya: - Room occupancy
berbeda dari data Front Desk. - Barang tamu tertinggal. - Kerusakan
fasilitas. - Amenities hilang. - Kondisi kamar tidak sesuai. - Dugaan
minibar discrepancy.

Laporan mencakup kamar, kategori, deskripsi, waktu, pelapor, dan bukti
opsional. Perubahan occupancy tetap harus diselesaikan Front Desk;
kerusakan diteruskan ke Engineering.

### HK-10 --- Maintenance Issue Reporting

-   Housekeeping dapat membuat laporan kerusakan dari task atau room
    detail.
-   Sistem membuat referensi laporan untuk Engineering.
-   Room maintenance status tidak otomatis berubah hanya karena laporan
    dibuat.
-   Jika kondisi membuat kamar tidak aman/tidak layak, supervisor atau
    role berwenang dapat meminta status Out of Service/Out of Order
    melalui workflow yang sesuai.
-   Hubungan antara housekeeping task dan engineering work order harus
    dapat ditelusuri.

### HK-11 --- Lost and Found

Mencatat: - Item description. - Room/area found. - Found date/time. -
Found by. - Storage location. - Item status. - Handover to
security/front office. - Claimant details sesuai kebijakan. - Returned
date/time dan penerima.

Data lost and found dibatasi berdasarkan role dan kebijakan privasi.
Sistem tidak boleh menampilkan informasi tamu yang tidak diperlukan.

### HK-12 --- Linen and Amenities (Basic)

MVP dapat mencatat kebutuhan atau penggunaan secara sederhana: - Linen
replacement required. - Amenities replenishment. - Missing/damaged linen
report. - Quantity dan notes. - Referensi ke inventory jika modul
Inventory sudah tersedia.

Stock deduction otomatis dapat ditunda sampai aturan inventory
disepakati.

### HK-13 --- Stayover and Turndown Schedule

-   Supervisor dapat membuat jadwal berdasarkan daftar in-house guest.
-   Hotel dapat menentukan frekuensi dan waktu layanan.
-   Guest request atau do-not-disturb policy harus dihormati.
-   Task tidak boleh dibuat jika layanan ditolak atau dibatasi oleh
    preferensi tamu sesuai aturan hotel.
-   Jadwal harus dapat diubah dan dicatat.

### HK-14 --- Public Area Task

-   Membuat task untuk lobby, corridor, restroom, meeting room, dan area
    publik lain.
-   Menetapkan lokasi, frekuensi, checklist, shift, dan petugas.
-   Menyimpan waktu pelaksanaan dan hasil inspeksi jika diperlukan.

### HK-15 --- Productivity and Reports

Laporan: - Tasks completed per attendant. - Average cleaning duration. -
Inspection pass/fail rate. - Re-clean rate. - Overdue tasks. - Room
readiness by time. - Task volume by floor/room type. - Lost and found
summary. - Maintenance issues reported by housekeeping.

Metrik harus mempertimbangkan jenis task dan tingkat kesulitan. Jangan
membandingkan produktivitas petugas hanya berdasarkan jumlah kamar tanpa
konteks.

### HK-16 --- Audit Trail

Catat: - Task create/assign/reassign. - Start/complete. - Checklist
submission. - Inspection pass/fail. - Re-clean. - Discrepancy report. -
Lost and found update. - Override status. - User, timestamp,
client/workstation, before/after, dan reason.

## 7. Aturan Bisnis

1.  Checkout berhasil memicu satu checkout cleaning task.
2.  Event checkout yang dikirim ulang tidak boleh membuat task duplikat.
3.  Task harus terkait dengan kamar/area yang valid.
4.  Petugas hanya dapat memulai atau menyelesaikan task sesuai
    permission dan assignment.
5.  Checklist wajib harus lengkap sebelum task disubmit.
6.  Jika inspection required, kamar belum siap hanya karena petugas
    menandai clean.
7.  Inspection fail menghasilkan re-clean workflow.
8.  Housekeeping tidak mengubah occupancy.
9.  Housekeeping tidak mengubah maintenance status tanpa permission.
10. Kamar dianggap ready jika occupancy vacant, housekeeping memenuhi
    policy, dan maintenance normal.
11. Task yang ditahan harus memiliki alasan.
12. Reassignment dan override dicatat.
13. Semua waktu menggunakan waktu server dan timezone properti.
14. Operasi task inti harus berjalan tanpa internet selama local server
    dan LAN tersedia.

## 8. User Flow

### 8.1 Checkout to Cleaning Task

``` mermaid
flowchart TD
    A["Front Desk Checkout Success"] --> B["Checkout Event"]
    B --> C["Generate Task Idempotently"]
    C --> D["Housekeeping Queue"]
    D --> E["Supervisor Assigns Attendant"]
    E --> F["Attendant Starts Cleaning"]
    F --> G["Complete Required Checklist"]
    G --> H["Submit Cleaning Result"]
    H --> I{"Inspection Required?"}
    I -->|No| J["Mark Inspected / Approved by Policy"]
    I -->|Yes| K["Supervisor Inspection"]
    K --> L{"Pass?"}
    L -->|No| M["Re-clean Required"]
    M --> F
    L -->|Yes| N["Mark Inspected"]
    J --> O["Recalculate Room Readiness"]
    N --> O
    O --> P["Notify Front Desk"]
```

### 8.2 Assignment and Task Execution

``` mermaid
flowchart TD
    A["Open Unassigned Task Board"] --> B["Review Floor and Priority"]
    B --> C["Select Attendant"]
    C --> D["Assign Task"]
    D --> E["Attendant Opens My Tasks"]
    E --> F["Start Task"]
    F --> G["Perform Cleaning"]
    G --> H["Complete Checklist"]
    H --> I["Submit"]
    I --> J["Waiting Inspection or Approved"]
```

### 8.3 Inspection and Re-clean

``` mermaid
flowchart TD
    A["Inspection Queue"] --> B["Supervisor Opens Room"]
    B --> C["Review Checklist and Inspect"]
    C --> D{"Pass?"}
    D -->|Yes| E["Set Housekeeping: Inspected"]
    D -->|No| F["Enter Rejection Reason"]
    F --> G["Set Re-clean Required"]
    G --> H["Reassign / Return to Attendant"]
    H --> I["Clean Again"]
    I --> A
    E --> J["Recalculate Room Readiness"]
```

### 8.4 Maintenance Issue from Housekeeping

``` mermaid
flowchart TD
    A["Attendant Finds Damage"] --> B["Create Maintenance Issue"]
    B --> C["Attach Room and Description"]
    C --> D["Notify Supervisor / Engineering"]
    D --> E["Engineering Reviews"]
    E --> F{"Room Unusable?"}
    F -->|Yes| G["Authorized User Sets OOO / OOS"]
    F -->|No| H["Create Normal Work Order"]
    G --> I["Maintenance Workflow"]
    H --> I
```

## 9. UI / Screen Requirements

### 9.1 Housekeeping Dashboard

-   KPI task cards.
-   Room readiness summary.
-   Task queue by status.
-   Overdue alerts.
-   Workload by attendant.
-   Filters for floor, building, shift, task type.
-   Local server connection and last refresh indicator.

### 9.2 Task Board

Kolom: - Task Number. - Room/Area. - Task Type. - Priority. - Assigned
Attendant. - Status. - Created Time. - Due Time. - Source.

### 9.3 My Tasks

-   Task list assigned to current user.
-   Task detail and notes.
-   Start task.
-   Checklist.
-   Submit completion.
-   Report issue.

### 9.4 Inspection Queue

-   Room and task information.
-   Attendant and completion time.
-   Checklist result.
-   Pass/fail action.
-   Inspection notes.
-   Re-clean reason.

### 9.5 Room Housekeeping History

-   Cleaning history.
-   Inspection history.
-   Re-clean history.
-   Discrepancy history.
-   Related maintenance issue references.

### 9.6 Lost and Found

-   Item list.
-   Search and filters.
-   Item detail.
-   Handover and claim status.

UI harus membedakan status menggunakan label teks dan indikator visual;
jangan mengandalkan warna saja.

## 10. Data Model Awal

Entitas konseptual: - `housekeeping_tasks` -
`housekeeping_task_assignments` - `housekeeping_checklist_templates` -
`housekeeping_checklist_items` - `housekeeping_task_checklist_results` -
`housekeeping_inspections` - `housekeeping_discrepancies` -
`housekeeping_lost_found_items` - `housekeeping_task_events`

Audit trail (HK-16) disimpan di tabel generik `audit_logs` dengan
`module = 'HOUSEKEEPING'`.

### Contoh field `housekeeping_tasks`

-   `id`
-   `task_number`
-   `task_type`
-   `room_id` (nullable for public area)
-   `area_id` (nullable for room task)
-   `source_event_type`
-   `source_event_id`
-   `priority`
-   `status`
-   `assigned_to`
-   `shift_id`
-   `due_at`
-   `started_at`
-   `completed_at`
-   `created_by`
-   `created_at`
-   `updated_at`
-   `version`

### Contoh field `housekeeping_inspections`

-   `id`
-   `task_id`
-   `inspector_id`
-   `result`
-   `notes`
-   `inspected_at`
-   `created_at`

### Idempotency

Sediakan unique constraint atau idempotency record berdasarkan kombinasi
sumber event dan jenis task agar satu checkout hanya menghasilkan satu
task checkout cleaning yang aktif.

Skema final harus diselaraskan dengan Room Master, Front Desk, dan
database design.

## 11. API Requirements (Draft)

Endpoint konseptual: - `GET /api/v1/housekeeping/dashboard` -
`GET /api/v1/housekeeping/tasks` - `POST /api/v1/housekeeping/tasks` -
`GET /api/v1/housekeeping/tasks/{id}` -
`POST /api/v1/housekeeping/tasks/{id}/assign` -
`POST /api/v1/housekeeping/tasks/{id}/start` -
`POST /api/v1/housekeeping/tasks/{id}/complete` -
`POST /api/v1/housekeeping/tasks/{id}/checklist` -
`POST /api/v1/housekeeping/tasks/{id}/inspection` -
`POST /api/v1/housekeeping/tasks/{id}/re-clean` -
`POST /api/v1/housekeeping/discrepancies` -
`POST /api/v1/housekeeping/maintenance-issues` -
`GET /api/v1/housekeeping/lost-and-found` -
`POST /api/v1/housekeeping/lost-and-found`

Persyaratan: - Permission diperiksa server-side. - Perubahan status
mengikuti state transition. - Idempotency untuk event-generated task dan
request completion. - Version check untuk update bersamaan. - Error code
konsisten: task_already_assigned, invalid_transition,
checklist_incomplete, inspection_required, permission_denied,
server_unavailable.

## 12. Offline, LAN, dan Reliability

-   Housekeeping task dan checklist tersimpan pada local server.
-   Semua desktop client melihat antrean dan perubahan melalui LAN.
-   Internet tidak diperlukan untuk assignment, cleaning update,
    checklist, inspection, atau room readiness.
-   Jika local server tidak tersedia, client menampilkan data terakhir
    dan menonaktifkan aksi tulis yang membutuhkan validasi pusat.
-   Event dari Front Desk diproses lokal.
-   Event checkout yang gagal menghasilkan task harus masuk retry/error
    queue dan dapat dipantau.
-   Cloud hanya menerima sinkronisasi sesuai kebijakan, bukan menjadi
    syarat untuk menjalankan housekeeping.

## 13. Non-Functional Requirements

### Consistency

-   Task generation idempotent.
-   State transition divalidasi di server.
-   Status kamar dihitung dari dimensi occupancy, housekeeping,
    maintenance.
-   Perubahan tersedia ke client LAN lain setelah tersimpan.

### Security and Privacy

-   RBAC per aksi.
-   Data lost and found dan guest notes dibatasi.
-   Audit trail untuk perubahan kritis.
-   Foto bukti (jika diaktifkan) memiliki akses dan retensi terkontrol.

### Performance

Target pilot yang perlu diuji: - Task board responsif pada volume task
hotel pilot. - Assignment dan update status tampil ke client LAN lain
dalam beberapa detik. - Dashboard memakai agregasi yang efisien dan
filter server-side.

### Reliability

-   Local database backup.
-   Retry queue untuk event.
-   Monitoring task generation failure.
-   Recovery test untuk database dan antrean event.
-   Tidak ada task hilang tanpa indikator error.

## 14. Acceptance Criteria

-   [ ] Checkout sukses membuat tepat satu housekeeping task.
-   [ ] Retry event checkout tidak membuat task duplikat.
-   [ ] Supervisor dapat assign dan reassign task.
-   [ ] Attendant melihat tugas yang menjadi tanggung jawabnya.
-   [ ] Attendant dapat memulai dan menyelesaikan task.
-   [ ] Checklist wajib harus lengkap sebelum submit.
-   [ ] Supervisor dapat melakukan inspeksi.
-   [ ] Inspeksi gagal menghasilkan re-clean workflow.
-   [ ] Inspeksi lolos mengubah housekeeping status sesuai policy.
-   [ ] Front Desk menerima pembaruan room readiness melalui LAN.
-   [ ] Housekeeping dapat melaporkan discrepancy.
-   [ ] Housekeeping dapat melaporkan kerusakan ke Engineering.
-   [ ] Lost and Found dapat dicatat dan ditelusuri.
-   [ ] Seluruh perubahan penting tercatat dalam audit trail.
-   [ ] Operasional berjalan tanpa internet selama local server dan LAN
    tersedia.
-   [ ] Client tidak mengklaim update berhasil jika local server tidak
    dapat dijangkau.

## 15. Test Scenarios Prioritas

1.  Checkout memicu satu cleaning task.
2.  Event checkout terkirim ulang.
3.  Supervisor assign task kepada attendant.
4.  Attendant mencoba membuka task milik orang lain tanpa permission.
5.  Checklist wajib tidak lengkap.
6.  Task diselesaikan dan menunggu inspeksi.
7.  Supervisor meloloskan inspeksi.
8.  Supervisor menolak inspeksi dan meminta re-clean.
9.  Re-clean selesai dan inspeksi ulang lolos.
10. Housekeeping melaporkan kerusakan yang membuat kamar tidak layak.
11. Engineering menerima referensi laporan.
12. Dua supervisor mengubah assignment task yang sama.
13. Local server terputus saat submit checklist.
14. Front Desk memantau perubahan room readiness.
15. Lost and Found dicatat, diserahkan, dan diklaim.

## 16. Risiko dan Mitigasi

  -----------------------------------------------------------------------
  Risiko                              Mitigasi
  ----------------------------------- -----------------------------------
  Task checkout duplikat              Idempotency key dan unique source
                                      reference

  Task tidak terbentuk                Retry queue, monitoring, dan error
                                      alert

  Kamar dianggap siap terlalu cepat   Readiness policy dan inspection

  Petugas mengubah tugas orang lain   RBAC dan assignment validation

  Checklist tidak konsisten           Template checklist terkontrol

  Maintenance dan housekeeping        Pisahkan status dan workflow
  bercampur                           

  Produktivitas tidak adil            Analisis berdasarkan task type dan
                                      konteks

  Internet terputus                   Local server dan LAN sebagai jalur
                                      operasional
  -----------------------------------------------------------------------

## 17. Pertanyaan Terbuka untuk Hotel Pilot

1.  Apakah semua kamar wajib diinspeksi supervisor atau hanya kategori
    tertentu?
2.  Apakah stayover cleaning dilakukan setiap hari?
3.  Apakah hotel menerapkan turndown service?
4.  Apakah housekeeping menangani minibar dan linen?
5.  Apakah petugas memakai workstation bersama atau perangkat
    masing-masing?
6.  Apakah checklist berbeda per room type?
7.  Apakah foto sebelum/sesudah diperlukan?
8.  Bagaimana prioritas untuk VIP, early arrival, dan room change?
9.  Apakah public area masuk MVP?
10. Apakah target waktu penyelesaian ditetapkan berdasarkan jenis task?

## 18. Keputusan yang Direkomendasikan untuk MVP

-   Checkout event membuat satu checkout cleaning task secara
    idempotent.
-   Supervisor melakukan assignment manual.
-   Attendant menggunakan My Tasks dan checklist.
-   Inspeksi supervisor dapat dikonfigurasi; default aktif untuk pilot
    sampai kebijakan hotel dipastikan.
-   Inspeksi gagal menghasilkan re-clean.
-   Room readiness dihitung dari occupancy, housekeeping, dan
    maintenance.
-   Maintenance issue diteruskan ke Engineering, bukan dikelola sebagai
    housekeeping status.
-   Lost and Found dasar dapat masuk MVP jika hotel pilot
    membutuhkannya.
-   Public area dan advanced linen management dapat ditunda.

------------------------------------------------------------------------

**Dokumen berikutnya:** `PRD-05-System-Architecture.md`

Dokumen tersebut akan menetapkan desain Tauri desktop, Rust local
server, PostgreSQL, LAN realtime, offline behavior, event processing,
backup/recovery, cloud sync, security boundary, deployment, dan
operational monitoring.
