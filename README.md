# AMS Hotelier

Platform operasional hotel yang offline-first. Satu local server per hotel,
dan client desktop terhubung lewat LAN.

## Struktur

- `server/`: local server (Rust, axum, sqlx) dan migration di
  `server/migrations/`.
- `desktop/`: client desktop (Tauri, React, TypeScript).
- `PRD/`: kebutuhan produk dan desain database.
- [TASKS.md](TASKS.md): daftar pekerjaan.
- [DECISIONS.md](DECISIONS.md): asumsi default.

## Menjalankan

Prasyarat: Rust, Visual C++ Build Tools, Node.js, dan PostgreSQL 17 dengan
database `ams_hotelier`.

Server (PowerShell):

```powershell
cd server
$env:DATABASE_URL = "postgres://USER:PASSWORD@localhost:5432/ams_hotelier"
cargo run
```

Server menjalankan migration saat start. Cek di
`http://127.0.0.1:8080/api/v1/health`.

User admin pertama (sekali saja, password diminta di terminal):

```powershell
cargo run -- create-admin admin "Nama Admin" H1 "Nama Hotel" Asia/Jakarta IDR
```

Test (butuh `DATABASE_URL` dengan hak membuat database):

```powershell
cargo test
```

Server belum memakai TLS. Jangan membukanya ke jaringan (`BIND_ADDR`)
sebelum TLS tersedia.

Desktop:

```powershell
cd desktop
npm install
npm run tauri dev
```
