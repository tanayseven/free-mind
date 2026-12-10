# 3. ULID identifiers and tombstones from the first table

Date: 2026-12-09 · Status: accepted

## Context

Sync between desktop and Android comes later (ROADMAP.md, Phase 5), but the PRD (§9.2) asks for
stable cross-device IDs, sync-safe deletion and source-device metadata. Adding these to every
table later would mean rewriting each one.

## Decision

Every syncable table has `id` (ULID), `created_at`, `updated_at`, `deleted_at`, `device_id` and
`version` from its first migration. Deleting sets `deleted_at`; it never removes the row.
Each installation creates a ULID device ID on first run.

## Consequences

- Queries must filter `deleted_at IS NULL`.
- Tombstones accumulate; once sync exists, they can be purged after every device has seen them.
- ULIDs sort by creation time, which keeps inserts and "newest first" cheap.
