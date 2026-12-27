# AMS Hotelier: Asumsi Default untuk Pertanyaan Pilot (D-09)

**Tanggal:** 27 Desember 2026\
**Status:** Asumsi kerja. Belum divalidasi dengan hotel pilot.

Dokumen ini menjawab pertanyaan terbuka di PRD dengan nilai default untuk
MVP. Jawaban diambil dari rekomendasi PRD bila ada. Selebihnya dipilih
opsi paling sederhana. Item bertanda **(setting)** harus dapat diubah per
property.

## Room Master (PRD 01 §13)

| No | Topik | Keputusan |
|----|-------|-----------|
| 1 | Lebih dari satu gedung | Didukung lewat entitas Building. |
| 2 | Pola nomor kamar | Teks bebas, unik per property. |
| 3 | Connecting/adjoining room | Tidak di MVP. Tulis di catatan internal. |
| 4 | Extra bed | Tidak dimodelkan. `max_occupancy` menjadi batas keras. |
| 5 | Yang boleh set Out of Order | Engineering Manager dan Hotel Manager (permission). |
| 6 | Approval supervisor | Tidak perlu, kecuali override. Cukup permission, alasan, dan audit. |
| 7 | Floor map visual | Tidak. Cukup tabel. |

## Reservation (PRD 02 §17)

| No | Topik | Keputusan |
|----|-------|-----------|
| 1 | Jenis reservasi | Walk-in, telepon, email, corporate. OTA dicatat manual. |
| 2 | Hold tentative | Menahan inventaris selama 24 jam **(setting)**. |
| 3 | Room type atau nomor kamar | Room type. Nomor kamar opsional. |
| 4 | Beberapa room type dalam satu reservasi | Ya, lewat `reservation_items`. |
| 5 | Deposit, cancellation, no-show | Deposit opsional. Biaya dicatat manual. No-show dapat ditandai mulai pukul 06.00 hari berikutnya **(setting)**. |
| 6 | Tarif berbeda per hari/musim | Satu tarif dasar per room type. Ubah manual dengan permission. |
| 7 | Aturan anak | Dihitung dalam `max_children` dan `max_occupancy`. Tanpa tarif khusus. |
| 8 | Group booking | Ditunda. |
| 9 | Cetak konfirmasi | Ya. |
| 10 | Sumber reservasi | `WALK_IN`, `PHONE`, `EMAIL`, `CORPORATE`, `OTA`, `OTHER`. |

## Front Desk (PRD 03 §17)

| No | Topik | Keputusan |
|----|-------|-----------|
| 1 | Early check-in gratis | Boleh bila kamar ready. Biaya manual opsional. |
| 2 | Late checkout | Cek konflik reservasi. Biaya dicatat manual. Jam standar check-in 14.00 dan check-out 12.00 **(setting)**. |
| 3 | Approval override room readiness | Wajib oleh supervisor, dengan alasan. |
| 4 | Lunas sebelum checkout | Default diblokir. Supervisor dapat override dengan alasan **(setting)**. |
| 5 | Beberapa kamar dalam satu stay | Tidak. Satu stay memakai satu kamar aktif. |
| 6 | Identitas semua penghuni | Wajib tamu utama. Penghuni lain opsional. Cek kewajiban hukum setempat. |
| 7 | Registration form | Dapat dicetak. Tanda tangan fisik, tidak disimpan di sistem. |
| 8 | Ubah tarif | Hanya pemegang `frontdesk.override_rate`. |
| 9 | Cashier shift terpisah | Tidak. Satu shift untuk receptionist dan cashier. |
| 10 | Isi handover | Saldo kas, pending guest issue, dan pending payment. |

## Housekeeping (PRD 04 §17)

| No | Topik | Keputusan |
|----|-------|-----------|
| 1 | Inspeksi wajib | Semua kamar **(setting)**. |
| 2 | Stayover harian | Ya, harian **(setting)**. Hormati do-not-disturb. |
| 3 | Turndown | Tidak di MVP. |
| 4 | Minibar dan linen | Linen dasar (HK-12). Minibar hanya laporan discrepancy. |
| 5 | Perangkat petugas | Workstation bersama. |
| 6 | Checklist per room type | Template per jenis task, opsional dibedakan per room type. |
| 7 | Foto sebelum/sesudah | Tidak. |
| 8 | Prioritas | VIP, lalu kedatangan hari ini, room change, checkout lain, stayover. |
| 9 | Public area | Ditunda. |
| 10 | Target waktu per task | Checkout 45 menit, stayover 20 menit, deep cleaning 120 menit **(setting)**. |

Angka target waktu pada nomor 10 adalah perkiraan awal, bukan dari PRD.

## Fasilitas dan Amenities (DB Design 02 §13)

| No | Topik | Keputusan |
|----|-------|-----------|
| 1 | Konfigurasi bed | String terkontrol. Tanpa tabel `room_type_beds`. |
| 2 | Towel dan bedsheet | Checklist housekeeping saja, belum inventory. |
| 3 | Pool dan gym | Informasi saja, tanpa booking slot. |
| 4 | Fasilitas rusak sementara | Catat di room override. Laporan maintenance dibuat manual. |
| 5 | Deskripsi multibahasa | Tidak. |
