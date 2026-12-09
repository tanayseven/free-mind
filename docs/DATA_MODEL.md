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

## Tables

Schema version 2. Migration 1 added `settings` and `blocked_websites`; migration 2 added
everything else.

Dates without a time (due, deferred, journal) are local calendar days, `YYYY-MM-DD`; the frontend
sends "today" so views follow the user's own calendar.

### `settings`

Device-local key-value store, one JSON value per key. A value that no longer parses reads as unset.

| Key | Type | Default |
|-----|------|---------|
| `device_id` | string (ULID) | created on first run |
| `unblock_waiting` | number (seconds) | `30` |
| `blocking_enabled` | boolean | `true` if the blocking helper is already installed, else `false` |
| `websites_seeded` | boolean | set once the default website list has been written |
| `preferences` | object | `notifyFocus`, `notifyReminders`, `notifyDue`, `reflectionPrompt` (all `true`), `reflectionAfter` (`"17:00"`) |
| `due_notified_date` | local date | last day the "due today" note was considered |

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

### `inbox_items`

Captures waiting to be sorted (FR-01.x). `kind` is `task`, `note`, `idea`, `question` or
`reminder`; only `title` is required. `origin_device_id` records where it was captured.
Processing sets `processed_at`, `processed_into_type` (`task`, `note`, `project`, `archive`) and
`processed_into_id`; the item then leaves the inbox. Archived items can be put back.

### `tasks`

| Column | Meaning |
|--------|---------|
| `title` | required |
| `next_action` | the smallest concrete next step, shown prominently |
| `status` | `todo`, `doing`, `waiting`, `done` (`completed_at` set while done) |
| `priority`, `energy_level` | `low` / `medium` / `high`, optional |
| `interest_level` | 1–5, optional |
| `estimated_minutes` | optional |
| `project_id` | optional |
| `due_date`, `deferred_until` | local dates, optional |
| `archived_at` | archived tasks leave every view except Archived, and stay searchable |
| `origin_device_id` | where it was created |

Views (`db/tasks.rs`), for open, unarchived tasks:

- **Today:** doing, due today or earlier, or deferred until today or earlier
- **Upcoming:** due or deferred to a later day (and not in Today)
- **Backlog:** everything else
- **Done** and **Archived** list the rest. Nothing is marked as failed; past due dates show as
  "was due …" in the calm `attention` colour.

### `task_events`

Append-only task history: `created`, `edited` (with the changed fields, and the previous next
action when it changed), `status`, `deferred`, `archived`, `unarchived`, `deleted`, `restored`,
`focusStarted` and `focusEnded` (with the session id, end reason and focused milliseconds).

### `projects`, `areas`

Projects have `name`, `description`, `status` (`active` / `done`), `archived_at` and an optional
`area_id`. Archiving an area keeps its projects and clears their area.

### `notes`

`kind` is `note` or `journal`. Notes have `title` and `body_md` (Markdown). Journal entries have
`journal_date`, one per day (unique index).

### `links`

From a note to a task or project (`from_type` is always `note` for now). Tombstoned on unlink.

### `focus_sessions`

| Column | Meaning |
|--------|---------|
| `task_id` / `objective` | what the session is about: a task, or free text when it isn't a task yet |
| `status` | `running`, `paused` or `ended`; at most one session is not `ended` (partial unique index) |
| `planned_ms` | planned length; null for open-ended |
| `started_at`, `ended_at` | UTC timestamps |
| `accumulated_ms`, `last_resumed_at` | elapsed = `accumulated_ms` + (now − `last_resumed_at` while running) |
| `end_reason` | `completed`, `stopped`, or `interrupted` (ended from the restart prompt) |
| `block_sites` | distraction blocking was turned on for the session and stops when it ends |

The transitions are `src-tauri/src/focus.rs`, a pure state machine tested with a fake clock.
Starting a session on a `todo` or `waiting` task moves it to `doing`.

### `session_contexts`

Where the user left off: `progress`, `decisions`, `blockers`, `open_questions`, `next_action`, for
a `session_id` and/or `task_id`. **Append-only**: editing a resume card adds a row, and the newest
row for a task is its current context. Saving one with a next action sets the task's
`next_action` (the old one goes into `task_events`). A form with every field blank saves nothing.

### `distractions`

Thoughts parked during a session (`session_id`, `text`). Reviewed at the end: `reviewed_at` is set
and, if sent to the inbox, `inbox_item_id` points at the new inbox item (kind `idea`). Links are
kept as text and never opened.

### `daily_plans`, `daily_plan_items`

One plan per local date (`local_date`, unique): `planning_note`, `reflection`, optional `energy`
(`low` / `medium` / `high`, chosen by the user), and `reflection_dismissed_at` ("Not today").
Items are the day's priorities (at most five): `task_id`, `position` and `carried_from_date` when
brought over from an earlier day. Items are tombstoned when taken off. Chosen priorities count as
Today.

### `reminders`

`title` and `fire_at` (UTC), optionally about a task (`target_type` = `task`, `target_id`). A
reminder fires once: `delivered_at` is set when it is shown, or when it would have been shown with
that notification kind turned off. The once-a-day "due today" note isn't stored here. The
`due_notified_date` setting records the day it last ran.

### `change_log`

One row per insert, update or tombstone of a syncable row (`entity`, `entity_id`, `op`, `version`,
`at`), written by triggers in the same transaction. `synced_at` stays empty until sync exists.

### `search_index`

FTS5 table (`unicode61`, diacritics removed) over tasks (title, next action, description),
projects, notes, journal entries, unsorted inbox items, each task's current session context
(entity `context`, indexed under the task's id with its title), and each day's planning note and
reflection (entity `plan`, titled with the date). Triggers keep it current; it holds
nothing that isn't in the source tables, so Settings → Your data → Rebuild search index
(`search::rebuild`) can recreate it. Queries match every word as a prefix, with FTS5 syntax
taken literally.
