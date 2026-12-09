# Data model

SQLite, opened by the app (never the helper). Schema changes are numbered files in
`src-tauri/migrations/`, embedded in the binary and applied in order inside a transaction;
`PRAGMA user_version` records how many have run. An older build refuses to open a database
that a newer one has migrated.

## Rules

- **Never edit a migration that has shipped.** Add a new numbered file.
- **Each phase adds its own tables** when it needs them, rather than creating everything up
  front, so the schema follows real use. The target entities are in [ROADMAP.md](ROADMAP.md) §3.
- **Syncable tables** carry the same metadata columns:

  | Column | Meaning |
  |--------|---------|
  | `id` | ULID, stable across devices |
  | `created_at`, `updated_at` | UTC RFC 3339 |
  | `deleted_at` | tombstone; rows are hidden, not deleted |
  | `device_id` | the device that last wrote the row |
  | `version` | incremented on every change |

- **Device-local tables** (like `settings`) don't need them.

## Tables (schema version 1)

### `settings`

Device-local key-value store, one JSON value per key. A value that no longer parses reads as unset.

| Key | Type | Default |
|-----|------|---------|
| `device_id` | string (ULID) | created on first run |
| `unblock_waiting` | number (seconds) | `30` |
| `blocking_enabled` | boolean | `true` if the blocking helper is already installed, else `false` |
| `websites_seeded` | boolean | set once the default website list has been written |

### `blocked_websites`

The website list for distraction blocking, one row per site (`www.` variants are added only
when blocking). Syncable columns, plus:

| Column | Meaning |
|--------|---------|
| `domain` | bare hostname, e.g. `youtube.com` |
| `category` | `Social`, `News`, `Video`, … or a user-made category |
| `enabled` | whether it is blocked |
| `position` | display order |

Saving the list (`save_blocked_websites`) updates changed rows, inserts new ones and tombstones
missing ones in one transaction. Unchanged rows keep their version.
