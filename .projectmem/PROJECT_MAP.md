# Project Map - AMS Hotelier

## Project purpose
AMS Hotelier: offline-first hotel operations platform. One local server per hotel, desktop clients over LAN. Planned stack (not final until PRD-05): Tauri desktop, Rust local server, PostgreSQL.

## Structure
- `PRD/` — product requirements (Indonesian). PRD 01 Room Master, PRD 02 Reservation, PRD 03 Front Desk, PRD 04 Housekeeping, Database Design 02 (Room Type, Facilities, Amenities). PRD 05 System Architecture and Database Design 01 (Core Entities) are drafts.
- `TASKS.md` — MVP task breakdown by phase, plus locked decisions D-01 to D-09.
- `DECISIONS.md` — default answers to PRD pilot questions (D-09).
- `server/` — Rust local server (axum, sqlx). `src/main.rs` runs migrations, serves `/api/v1/health`, and defines `ApiError`. `src/access.rs` has the `CurrentUser` and `Access` extractors: every protected handler takes one and calls `access.require("...")`, and filters queries by `access.property_id`. `src/property.rs` is the hotel profile (read only). `src/auth.rs` has login, logout, the `create-admin` command, and its test (`cargo test` uses `sqlx::test`). Migrations in `server/migrations/` (kept LF by `.gitattributes`).
- `desktop/` — Tauri + React + TypeScript client (skeleton).

## Relationships
- Module dependency order: Room Master, then Reservation, then Front Desk, then Housekeeping.
- Front Desk checkout emits an event that creates a Housekeeping task (idempotent).
- Housekeeping inspection result feeds room readiness back to Front Desk.
