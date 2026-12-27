# projectmem - AMS Hotelier

_Last updated: 2026-12-27_

## Project purpose
AMS Hotelier: offline-first hotel operations platform. One local server per hotel, desktop clients over LAN. Planned stack (not final until PRD-05): Tauri desktop, Rust local server, PostgreSQL.

## Recent issues
- No issues logged yet.

## Decisions
- Product name is AMS Hotelier (formerly HotelNexa). All PRD contents and filenames renamed: PRD/AMS_Hotelier_*.md. [PRD/]
- D-01: hotel entity is table `properties` with column `property_id`, for scalability. [PRD/]
- D-02: room type capacity follows DB Design 02: max_adults, max_children, max_occupancy. No standard capacity field. [PRD/]
- D-03: housekeeping status enum follows PRD 04 §5.1 (8 values). [PRD/]
- D-04: stay_room_assignments (PRD 03) is the only room assignment table; guest_stays is created with status EXPECTED at pre-assignment. [PRD/]
- D-05: one generic audit_logs table with a `module` column for filtering per function; no per-module audit tables. [PRD/]
- D-06: all API endpoints use the /api/v1 prefix. [PRD/]
- D-09: PRD pilot questions use default assumptions in DECISIONS.md until validated with a pilot hotel. [DECISIONS.md]

## Notes
- Initial commit
- New feature: Add PRD documents and MVP task breakdown [PRD/AMS_Hotelier_Database_Design_02_Room_Type_Facilities_Amenities.md]

## Key files
- `PRD/`
- `README.md`
- `PRD/AMS_Hotelier_PRD_03_Front_Desk_Management.md`
- `PRD/AMS_Hotelier_Database_Design_02_Room_Type_Facilities_Amenities.md`
- `TASKS.md`
- `PRD/AMS_Hotelier_PRD_02_Reservation_Management.md`
- `PRD/AMS_Hotelier_PRD_01_Room_Master.md`
- `PRD/AMS_Hotelier_PRD_04_Housekeeping_Management.md`
- `.codegraph/.gitignore`
- `DECISIONS.md`

## Open questions
- None logged yet.
