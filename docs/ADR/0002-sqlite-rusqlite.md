# 2. SQLite through rusqlite, with SQLite compiled in

Date: 2026-12-09 · Status: accepted

## Context

The PRD asks for transactional local storage, explicit migrations and FTS5 full-text search,
working offline on every platform the app is packaged for (including Alpine/musl and FreeBSD).

## Decision

Use `rusqlite` with the `bundled` feature. Migrations are plain SQL files in
`src-tauri/migrations/`, embedded with `include_str!` and tracked with `PRAGMA user_version`.
No ORM and no migration framework.

## Consequences

- No system SQLite is needed, and FTS5 is available everywhere.
- The binary grows by about 1 MB.
- Queries are hand-written SQL; repository functions in `src-tauri/src/db/` keep them in one place.
