# projectmem - AMS Hotelier

_Last updated: 2026-12-30_

## Project purpose
AMS Hotelier: offline-first hotel operations platform. One local server per hotel, desktop clients over LAN. Planned stack (not final until PRD-05): Tauri desktop, Rust local server, PostgreSQL.

## Recent issues
- [DONE] #0001 Master screen: clicking Tambah while the list is still loading opens a form that closes itself when loading finishes, losing input. [desktop/src/Master.tsx] (fixed)

## Decisions
- Product name is AMS Hotelier (formerly HotelNexa). All PRD contents and filenames renamed: PRD/AMS_Hotelier_*.md. [PRD/]
- D-01: hotel entity is table `properties` with column `property_id`, for scalability. [PRD/]
- D-02: room type capacity follows DB Design 02: max_adults, max_children, max_occupancy. No standard capacity field. [PRD/]
- D-03: housekeeping status enum follows PRD 04 §5.1 (8 values). [PRD/]
- D-04: stay_room_assignments (PRD 03) is the only room assignment table; guest_stays is created with status EXPECTED at pre-assignment. [PRD/]
- D-05: one generic audit_logs table with a `module` column for filtering per function; no per-module audit tables. [PRD/]
- D-06: all API endpoints use the /api/v1 prefix. [PRD/]
- D-09: PRD pilot questions use default assumptions in DECISIONS.md until validated with a pilot hotel. [DECISIONS.md]
- PRD 05 stack approved: Tauri + React + TypeScript client; Rust axum + sqlx server; PostgreSQL 17; WebSocket notifications; LAN TLS; Argon2id; daily pg_dump with 14-day retention default. [PRD/AMS_Hotelier_PRD_05_System_Architecture.md]
- rooms design approved: new rooms start DIRTY; room_number stored uppercase/trimmed, unique per property; optional capacity_override; only one maintenance period per room (scheduling belongs to Engineering later). [PRD/AMS_Hotelier_Database_Design_01_Core_Entities.md]
- Auth design approved: users are global (unique lowercase username), roles belong to a property, permission codes seeded by migration (room.*, admin.*, audit.view added), server-side sessions store token hash, login lockout fields. [PRD/AMS_Hotelier_Database_Design_01_Core_Entities.md]
- Auth policy: session expires 12 hours after login, no idle timeout (user choice). Account locks for 15 minutes after 5 failed logins. audit_logs design approved (append-only, module CHECK list). [server/]
- API property context is the X-Property-Id header. Protected handlers take access::Access (or CurrentUser) and call require(permission); queries must filter by access.property_id. GET /api/v1/auth/me lists properties and permissions. [server/src/access.rs]
- Master data uses generic handlers in master.rs: PATCH requires version; unknown fields are rejected; no DELETE (use is_active); active rooms require active building, floor, and room type, so parents with active rooms cannot be deactivated. [server/src/master.rs]
- User admin guards: no editing your own account or a role you hold; account fields of users with roles on another property are locked; touching admin.* roles or their holders requires admin.role.manage; password reset or disable revokes sessions. [server/src/admin.rs]

## Notes
- gotcha: sqlx migration checksums are byte-based; Windows autocrlf would break them, so .gitattributes forces eol=lf on server/migrations/*.sql.
- New feature: Add architecture PRD, core entity design, and project skeleton [desktop/index.html]
- New feature: Add floors, room_types, and rooms design and migrations [server/migrations/0003_floors.sql]
- New feature: Add users, roles, sessions, and permission seed [server/migrations/0006_users_roles.sql]
- New feature: Add audit_logs, login, logout, and first-admin command [server/migrations/0008_audit_logs.sql]
- New feature: Add session and permission checks [server/src/access.rs]
- New feature: Add user, role, and master data APIs [server/src/access.rs]
- UI end-to-end check: headless Edge driven over CDP from Node (no extra dependency), with a temporary database. Server allows CORS from tauri.localhost and, in debug builds only, the Vite origin localhost:1420.
- New feature: Add desktop login and master data screens [desktop/src/App.tsx]
- gotcha: a running dev server locks server/target/debug/ams-server.exe on Windows. Build with CARGO_TARGET_DIR=target/claude while the user's `cargo run` is active.

## Key files
- `PRD/`
- `TASKS.md`
- `PRD/AMS_Hotelier_Database_Design_01_Core_Entities.md`
- `PRD/AMS_Hotelier_PRD_05_System_Architecture.md`
- `server/src/main.rs`
- `README.md`
- `server/src/auth.rs`
- `server/Cargo.toml`
- `server/Cargo.lock`
- `server/src/access.rs`
- `PRD/AMS_Hotelier_Database_Design_02_Room_Type_Facilities_Amenities.md`
- `server/src/property.rs`
- `server/src/master.rs`
- `server/src/admin.rs`
- `desktop/src/Master.tsx`
- `PRD/AMS_Hotelier_PRD_01_Room_Master.md`
- `PRD/AMS_Hotelier_PRD_04_Housekeeping_Management.md`
- `PRD/AMS_Hotelier_PRD_02_Reservation_Management.md`
- `.codegraph/.gitignore`
- `PRD/AMS_Hotelier_PRD_03_Front_Desk_Management.md`

## Open questions
- None logged yet.
