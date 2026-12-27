# AMS Hotelier --- PRD 05: System Architecture

**Dokumen:** Product Requirements Document (PRD)\
**Versi:** 0.1 --- Draft\
**Tanggal:** 27 Desember 2026\
**Status:** Pilihan teknologi disetujui pada 27 Desember 2026.\
**Dependensi:** PRD 01 sampai PRD 04

------------------------------------------------------------------------

## 1. Topologi

``` mermaid
flowchart LR
    C1["Desktop client (Tauri)"] -->|HTTPS + WebSocket, LAN| S["Local server (Rust)"]
    C2["Desktop client (Tauri)"] --> S
    S --> D[("PostgreSQL 17")]
    S --> B["Backup lokal"]
```

Satu local server per property. Client tidak pernah mengakses database
langsung.

## 2. Komponen

| Komponen | Teknologi | Tanggung jawab |
|----------|-----------|----------------|
| Desktop client | Tauri, React + TypeScript | UI dan status koneksi |
| Local server | Rust, axum, sqlx | API `/api/v1`, aturan bisnis, RBAC, audit, event |
| Database | PostgreSQL 17 | Sumber kebenaran, constraint, transaksi |

Server dibuat sebagai satu aplikasi dengan modul per domain (auth,
room, reservation, frontdesk, housekeeping). Tidak ada microservice.

## 3. API dan konkurensi

- Semua endpoint memakai prefix `/api/v1` dan JSON.
- Request memakai `Authorization: Bearer <token>`. Endpoint yang terikat
  property juga memakai header `X-Property-Id`. Client mendapat daftar
  property dan permission dari `GET /api/v1/auth/me`.
- Update memakai kolom `version`. Versi yang tidak cocok menghasilkan
  error konflik.
- Aksi create, confirm, check-in, dan checkout memakai idempotency key.
- Alokasi inventaris memakai transaksi dan row lock.
- Format error: `code`, `message`, dan `details`.

## 4. Realtime LAN

Server mengirim notifikasi perubahan lewat WebSocket. Pesan
hanya berisi jenis entitas dan ID. Client lalu mengambil data lewat API,
sehingga permission tetap dicek di satu tempat. Setelah tersambung
ulang, client memuat ulang data.

## 5. Event processing

Event, misalnya checkout, ditulis ke tabel `outbox_events` dalam
transaksi yang sama dengan perubahan datanya. Worker di dalam server
memproses event tersebut. Unique constraint pada sumber event mencegah
task ganda. Event gagal dicoba ulang dan tampil ke administrator. Tidak
ada message broker.

## 6. Perilaku offline

- Internet tidak dibutuhkan untuk operasional.
- Jika server tidak terjangkau, client menampilkan data terakhir dan
  menonaktifkan aksi tulis.
- Client tidak menyimpan transaksi final secara lokal.

## 7. Keamanan

- Koneksi LAN memakai TLS dengan sertifikat lokal.
- Password di-hash dengan Argon2id.
- Session token disimpan di server sehingga dapat dicabut. Session habis
  12 jam setelah login, tanpa idle timeout.
- Akun terkunci 15 menit setelah 5 kali gagal login.
- Permission dan `property_id` dicek di server pada setiap request.
- PostgreSQL hanya menerima koneksi dari mesin server. Aplikasi memakai
  user database tersendiri, bukan `postgres`.
- Secret disimpan di konfigurasi server, tidak di repository.

## 8. Backup dan recovery

- `pg_dump` terjadwal setiap hari, dengan retensi yang dapat diatur
  (default 14 hari).
- Salinan ke media di luar mesin server, terenkripsi.
- Restore diuji secara berkala.
- Backup harian berarti data sampai 24 jam dapat hilang. Jika hotel
  tidak dapat menerima risiko ini, tambahkan WAL archiving.

## 9. Deployment dan monitoring

- Server berjalan sebagai Windows Service. Client dipasang lewat
  installer Tauri.
- Server menyediakan `GET /api/v1/health` dan log berputar (rotating
  log).
- Migration dijalankan saat upgrade, setelah backup.
- UPS disarankan untuk mesin server.

## 10. Di luar MVP

Cloud sync, multi-property dalam satu server, dan high availability.
Kolom `property_id` sudah disiapkan untuk perluasan multi-property.

## 11. Struktur repository

``` text
server/        Rust local server
server/migrations/
desktop/       Tauri client
PRD/
```
