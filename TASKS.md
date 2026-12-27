# AMS Hotelier: Task Pengerjaan MVP

**Sumber:** PRD 01–04 dan Database Design 02 di folder [PRD/](PRD/)\
**Versi:** 0.1, Draft\
**Tanggal:** 27 Desember 2026

Urutan fase mengikuti dependensi antar modul: Room Master, lalu
Reservation, Front Desk, dan Housekeeping. Setiap fase dianggap selesai
jika acceptance criteria dan test scenarios di PRD terkait lulus.

## Asumsi

- Stack mengikuti rencana di PRD 04 (bagian "Dokumen berikutnya"):
  Tauri desktop client, Rust local server, dan PostgreSQL. PRD-05 System
  Architecture belum ditulis, jadi stack belum final.
- Satu hotel per local server (PRD 01 §14).
- Local server adalah satu-satunya sumber kebenaran. Client tidak
  menyimpan transaksi final secara lokal.

## Keputusan yang harus dikunci sebelum coding

PRD saat ini memiliki beberapa ketidakcocokan. Selesaikan item ini
sebelum migration pertama dibuat.

- [ ] **D-01 Nama entitas hotel.** PRD 01 memakai `Hotel`, sedangkan
      DB Design 02 memakai tabel `properties` dan `property_id`.
- [ ] **D-02 Kapasitas room type.** PRD 01 RM-04 memakai kapasitas
      standar dan maksimum. DB Design 02 §4 memakai `max_adults`,
      `max_children`, dan `max_occupancy` tanpa kapasitas standar.
- [ ] **D-03 Enum status housekeeping.** PRD 01 §5.3 punya 4 nilai.
      PRD 04 §5.1 punya 8 nilai, termasuk `ASSIGNED`,
      `INSPECTION_PENDING`, `RE_CLEAN_REQUIRED`, dan `ON_HOLD`.
- [ ] **D-04 Tabel room assignment.** Ada tiga nama untuk konsep yang
      sama: `reservation_room_assignments` (PRD 02),
      `stay_room_assignments` (PRD 03), dan `RESERVATION_ROOMS`
      (DB Design 02). Pilih satu sumber data.
- [ ] **D-05 Audit trail.** Tentukan satu tabel `audit_logs` generik atau
      tabel per modul (`reservation_audit_logs`,
      `frontdesk_activity_logs`, `housekeeping_task_events`).
- [ ] **D-06 Prefix API.** DB Design 02 §11 tidak memakai `/api/v1`,
      sedangkan PRD lain memakainya.
- [ ] **D-07 Modul tanpa PRD.** Guest Profile, Rate Plan, Finance/Folio,
      dan Engineering/Work Order sudah direferensikan, tetapi belum
      punya PRD. Tentukan versi minimum untuk MVP.
- [ ] **D-08 Database Design 01.** DB Design 02 merujuk ke entitas inti
      (hotel, building, floor, room) yang belum didesain.
- [ ] **D-09 Pertanyaan pilot.** Jawab pertanyaan terbuka di PRD 01 §13,
      PRD 02 §17, PRD 03 §17, PRD 04 §17, dan DB Design 02 §13.

## Fase 0: Fondasi

- [ ] **T0-01** Tulis PRD-05 System Architecture: desktop, local server,
      database, LAN realtime, event processing, backup, dan security.
- [ ] **T0-02** Tulis Database Design 01 (Core Entities) dan selesaikan
      D-01 sampai D-06.
- [ ] **T0-03** Siapkan struktur repo: local server, desktop client, dan
      migration database.
- [ ] **T0-04** Siapkan PostgreSQL lokal dan migration tool.
- [ ] **T0-05** Autentikasi: login, password hashing, dan session
      timeout.
- [ ] **T0-06** RBAC dengan permission per aksi yang dicek di server.
      Seed permission dari PRD 02 §4, PRD 03 §4, dan PRD 04 §4.
- [ ] **T0-07** Audit trail: pengguna, role, waktu server, workstation,
      nilai sebelum dan sesudah, serta alasan. Audit tidak dapat diedit
      atau dihapus dari UI.
- [ ] **T0-08** Standar API: error code konsisten, optimistic
      concurrency (`version` atau `If-Match`), idempotency key, dan
      pagination.
- [ ] **T0-09** Push event realtime ke semua client di LAN.
- [ ] **T0-10** Perilaku client: indikator koneksi ke local server, mode
      read-only saat server tidak terjangkau, pencegahan double submit,
      dan tidak menampilkan sukses sebelum server mengonfirmasi.
- [ ] **T0-11** Simpan semua timestamp dalam UTC dan tampilkan sesuai
      zona waktu hotel.

## Fase 1: Room Master (PRD 01 dan DB Design 02)

- [ ] **T1-01** Hotel Profile (RM-01): kode properti unik, zona waktu
      dan mata uang wajib.
- [ ] **T1-02** Building (RM-02): CRUD, nonaktifkan, kode unik per hotel.
- [ ] **T1-03** Floor (RM-03): CRUD, urutan tampilan, nomor unik per
      gedung.
- [ ] **T1-04** Room Type (RM-04, DB Design 02 §4): validasi kapasitas,
      smoking policy, dan soft delete.
- [ ] **T1-05** Room (RM-05): nomor unik termasuk kamar nonaktif, relasi
      gedung, lantai, dan room type wajib valid. Kamar tidak dapat
      diaktifkan jika induknya nonaktif.
- [ ] **T1-06** Room Status (RM-06): tiga dimensi status terpisah
      (occupancy, housekeeping, maintenance), aturan transisi, dan
      alasan wajib untuk Out of Order atau Out of Service. Occupied ke
      Vacant hanya lewat checkout.
- [ ] **T1-07** Facility catalog, room type facilities, dan room facility
      overrides (DB Design 02 §5).
- [ ] **T1-08** Property facilities (DB Design 02 §6).
- [ ] **T1-09** Amenity catalog, room type amenity rules, dan room
      amenity overrides (DB Design 02 §7).
- [ ] **T1-10** Room List dengan filter dan ringkasan status (RM-07),
      serta Room Detail (RM-08).
- [ ] **T1-11** UI Master Configuration (PRD 01 §8.4).
- [ ] **T1-12** (Opsional) Impor massal kamar dari CSV (RM-05).

**Selesai jika:** PRD 01 §10 dan DB Design 02 §12 lulus.

## Fase 2: Reservation (PRD 02)

- [ ] **T2-01** Guest Profile minimum: cari, buat, dan peringatan profil
      duplikat (prasyarat dari D-07).
- [ ] **T2-02** Tarif dasar per room type. `rate_plan_id` boleh kosong
      di MVP.
- [ ] **T2-03** Availability engine (RSV-01, §7.1): sellable inventory
      dikurangi committed reservations, interval
      `[arrival_date, departure_date)`, dan policy hold untuk
      `TENTATIVE` yang dapat dikonfigurasi.
- [ ] **T2-04** Buat reservasi dan draft (RSV-02) dengan nomor reservasi
      unik.
- [ ] **T2-05** Konfirmasi reservasi (RSV-03, §7.2): validasi ulang
      secara atomik, row locking, dan idempotency key.
- [ ] **T2-06** Ubah reservasi (RSV-04, §7.3): validasi ulang, ringkasan
      perubahan, dan inventaris lama tetap ditahan sampai perubahan
      berhasil.
- [ ] **T2-07** Batalkan reservasi (RSV-05): alasan wajib, inventaris
      dilepas setelah tersimpan.
- [ ] **T2-08** Pencatatan deposit manual (RSV-06).
- [ ] **T2-09** No-show dengan grace period yang dapat dikonfigurasi
      (RSV-07).
- [ ] **T2-10** Room assignment (§7.4).
- [ ] **T2-11** (Jika pilot butuh) Group reservation dasar (RSV-09).
- [ ] **T2-12** Reservation list, calendar, laporan, serta arrival dan
      departure board (RSV-10, RSV-11, §9).
- [ ] **T2-13** Status history dan audit trail (RSV-12).

**Selesai jika:** PRD 02 §14 dan test scenarios §15 lulus, terutama
skenario dua client memesan unit terakhir secara bersamaan.

## Fase 3: Front Desk (PRD 03)

- [ ] **T3-01** Folio minimum: saldo dan pencatatan pembayaran dasar
      (FD-13, prasyarat dari D-07).
- [ ] **T3-02** Front Desk Dashboard dengan pembaruan realtime (FD-01).
- [ ] **T3-03** Guest search dan registration dengan masking data
      identitas (FD-02, FD-03).
- [ ] **T3-04** Arrival Board, Departure Board, dan In-house Board
      (§5.2–§5.4).
- [ ] **T3-05** Pre-arrival dan room assignment dengan room readiness
      policy (FD-05, FD-06).
- [ ] **T3-06** Walk-in lewat validasi inventaris (FD-04, RSV-08).
- [ ] **T3-07** Check-in atomik (FD-07).
- [ ] **T3-08** Extend stay (FD-09).
- [ ] **T3-09** Room transfer (FD-10).
- [ ] **T3-10** Checkout atomik (FD-11): occupancy menjadi Vacant,
      housekeeping menjadi Dirty, dan event checkout dikirim ke
      Housekeeping.
- [ ] **T3-11** Early check-in dan late checkout (FD-12).
- [ ] **T3-12** (Jika pilot butuh) Shift dan handover (FD-14).
- [ ] **T3-13** Template cetak dokumen (FD-15).
- [ ] **T3-14** Audit dan activity history (FD-16).

**Selesai jika:** PRD 03 §14 dan test scenarios §15 lulus.

## Fase 4: Housekeeping (PRD 04)

- [ ] **T4-01** Model task dan state transition (HK-03, §5.1).
- [ ] **T4-02** Task otomatis dari event checkout secara idempotent,
      dengan retry dan error queue (HK-02).
- [ ] **T4-03** Snapshot amenities ke housekeeping task (DB Design 02
      §8).
- [ ] **T4-04** Assignment manual oleh supervisor (HK-04).
- [ ] **T4-05** Housekeeping Dashboard (HK-01) dan My Tasks (HK-05).
- [ ] **T4-06** Template cleaning checklist (HK-06).
- [ ] **T4-07** Inspeksi dan re-cleaning (HK-07, HK-08). Hasil inspeksi
      menghitung ulang room readiness dan memberi tahu Front Desk.
- [ ] **T4-08** Room discrepancy dan laporan kerusakan ke Engineering
      (HK-09, HK-10).
- [ ] **T4-09** (Jika pilot butuh) Lost and found (HK-11).
- [ ] **T4-10** Linen dan amenities dasar (HK-12).
- [ ] **T4-11** Jadwal stayover dan turndown (HK-13).
- [ ] **T4-12** Laporan produktivitas dan audit trail (HK-15, HK-16).

**Selesai jika:** PRD 04 §14 dan test scenarios §15 lulus.

## Fase 5: Kesiapan Pilot

- [ ] **T5-01** Backup terjadwal, retensi, enkripsi, restore, dan uji
      restore.
- [ ] **T5-02** Test end-to-end: reservasi, check-in, checkout,
      housekeeping, sampai kamar ready kembali.
- [ ] **T5-03** Test konkurensi dengan beberapa client di LAN.
- [ ] **T5-04** Test koneksi ke local server terputus: UI tidak boleh
      menampilkan sukses.
- [ ] **T5-05** Installer local server dan desktop client.
- [ ] **T5-06** Log error dan monitoring untuk administrator.

## Ditunda (di luar MVP)

Sesuai bagian "Di Luar Cakupan" dan rekomendasi MVP di setiap PRD:

- Channel manager, OTA, booking engine publik, dan payment gateway.
- Dynamic pricing dan revenue management.
- Multi-property dalam satu database.
- Mobile app, IoT, digital key, dan OCR identitas.
- Stock ledger, laundry tracking, dan facility slot booking.
- Public area task (HK-14) dan advanced linen management.
