# Chitta — Implementation Plan

This plan turns the current app, a website blocker, into Chitta as described in
*Chitta — Product Requirements Document and Implementation Plan* (v1.0, December 2026).
Requirement IDs (FR-xx.x) refer to that document.

The core loop to build is **Capture → Understand → Plan → Focus → Remember → Resume → Reflect**.
The thing that makes Chitta different is **context preservation**: what the user was doing, what they
learned, what is still open, and the next concrete action. A timer or a blocker on its own is not enough.

---

## 1. Where we start from

| Area | Today | What the PRD needs |
|------|-------|--------------------|
| Shell | Tauri v2 + Rust, Svelte 5, Tailwind 4, shadcn-style `ui/` components | Desktop shell with tray, global shortcut, notifications, autostart |
| Persistence | In-memory stubs (`load_blocked_websites`, `load_settings`) | SQLite with migrations, FTS5, backup/restore, export |
| Navigation | One page with tabs: Home (Free / Timer / Schedule / Pomodoro block modes), Websites, Settings | Home, Focus, Tasks, Memory, Insights, plus a global Quick Capture |
| Focus | Block modes with countdowns in the frontend | Focus sessions tied to tasks, timestamp-based timing, survive restart |
| Blocking | Working privileged daemon editing the hosts file on 5 OS families | Optional, opt-in, post-MVP, behind a platform adapter |
| Tray | Status + start/stop blocking | Quick access, quick capture, current session |
| Android | None | Native companion |
| Packaging | ~20 formats, CI release pipeline | Keep it working |

### Changes to the PRD's recommended stack

The PRD recommends **Wails + Go**. This repo already moved from Wails to **Tauri v2 + Rust**, and
everything the PRD asks of the desktop shell exists as an official Tauri plugin. **Keep Tauri + Rust.**
In the PRD, read "Go" as "Rust" for desktop application logic.

| PRD layer | PRD recommendation | Plan |
|-----------|--------------------|------|
| Desktop UI | Wails + Svelte 5 + TS | **Tauri v2** + Svelte 5 + TS (current) |
| Desktop styling | Tailwind + shadcn-svelte | Tailwind 4 + current `ui/` components (already shadcn-svelte style) |
| Desktop logic | Go | **Rust** (`src-tauri`) |
| Desktop persistence | SQLite | `rusqlite` (`bundled` feature, FTS5 enabled) |
| Search | SQLite FTS5 | FTS5 external-content tables, rebuildable |
| Contracts | OpenAPI + JSON Schema | JSON Schema in `contracts/`, OpenAPI when sync starts |
| Android | Kotlin + Compose + Room | Same (see open decision D2) |
| Sync service | Go | Open decision D4: Rust (`axum`) shares types with the desktop; Go only if there is a reason |

Tauri plugins to add over the phases: `tauri-plugin-global-shortcut`, `tauri-plugin-notification`,
`tauri-plugin-autostart`, `tauri-plugin-dialog` (export/backup file pickers), `tauri-plugin-single-instance`.

### What happens to the blocker

The PRD makes blocking optional and post-MVP. The blocker is what this app does today, and the daemon,
installers and packaging work. So:

- **Don't delete or regress it.** Phase 0 moves it out of the Home screen into **Settings → Distraction
  blocking** (the current Websites tab and block modes), off by default for new users.
- The daemon's first-run admin prompt only appears when the user turns blocking on, not at app start.
- Phase 5 connects it to focus sessions: optionally "block distracting sites during this session".
- The hosts-file daemon becomes the first implementation of a `BlockingAdapter` (PRD §5.9).

### Repository layout

PRD Appendix A proposes `apps/desktop`, `apps/android`, `packages/contracts`, `services/sync`.
Moving `frontend/` and `src-tauri/` would break most of the packaging scripts and CI for no user benefit,
so keep them where they are and add new top-level directories alongside:

```
frontend/           desktop UI (unchanged location)
src-tauri/          desktop Rust app + daemon (unchanged location)
android/            Phase 3: Kotlin + Compose companion
contracts/schemas/  Phase 0: JSON Schema per entity (shared by desktop and Android)
contracts/openapi/  Phase 4: sync API
services/sync/      Phase 4: optional self-hostable sync service
docs/               PRD.md, ARCHITECTURE.md, DATA_MODEL.md, ADR/, this file
```

---

## 2. Target desktop architecture

```
Svelte UI (routes: Home, Focus, Tasks, Memory, Insights, Settings; Quick Capture window)
    ↓ invoke / events            frontend/src/lib/api/*.ts  (typed wrappers, one file per service)
Tauri commands                   src-tauri/src/commands/*.rs (thin: validate, call service, map errors)
Application services             src-tauri/src/services/
    capture · tasks · planning · focus · context · notes · search · export · reminders
Domain                           src-tauri/src/domain/  (entities, IDs, focus state machine, pure logic)
Persistence                      src-tauri/src/db/      (connection, migrations, repositories, FTS)
Platform adapters                src-tauri/src/platform/
    notifications · shortcut · autostart · blocking (→ existing daemon/ipc/hosts)
```

Rules:

- **Domain logic is pure and takes a clock.** The focus state machine and planning suggestions accept
  `now` as an argument, so tests don't sleep.
- **One SQLite connection per process** behind a `Mutex` in Tauri state. Multi-step writes go through
  `db.transaction(|tx| …)` (PRD §11.2).
- **The database belongs to the user, not the daemon.** It lives in the app data dir
  (`~/Library/Application Support/tech.tanay.chitta/chitta.db` and the equivalent paths elsewhere).
  The daemon stays as small as it is now: hosts file only.
- **Commands return `Result<T, String>`**, not the current `""` / `"Error: …"` strings. Migrate the
  existing blocking commands to this in Phase 0, so all commands follow one convention.
- **Background work runs in Rust**, not in the webview: the focus timer deadline, reminders and
  notifications keep working when the window is hidden (PRD §6.1).
- Split `lib.rs` into `commands/` as commands are added. It is already the largest Rust file.

---

## 3. Data model

Implements PRD §9. Every syncable table gets the same metadata columns from the first migration. They
cost almost nothing now and avoid rewriting every table in Phase 4.

```sql
-- common to every syncable entity
id          TEXT PRIMARY KEY,      -- ULID (ulid crate on desktop, ulid-kotlin on Android)
created_at  TEXT NOT NULL,         -- UTC RFC 3339, displayed in local time
updated_at  TEXT NOT NULL,
deleted_at  TEXT,                  -- tombstone; rows are never hard-deleted while sync exists
device_id   TEXT NOT NULL,         -- source device (FR-01.6)
version     INTEGER NOT NULL DEFAULT 1
```

| Table | Key fields (beyond the common ones) | Notes |
|-------|--------------------------------------|-------|
| `areas` | `name`, `archived_at` | |
| `projects` | `area_id`, `name`, `description`, `status`, `archived_at` | |
| `inbox_items` | `kind` (task/note/idea/question/reminder), `title`, `body`, `processed_at`, `processed_into_type`, `processed_into_id` | FR-01.x |
| `tasks` | `title`, `description`, `status` (inbox/todo/doing/waiting/done/archived), `priority`, `project_id`, `next_action`, `estimated_minutes`, `energy_level`, `interest_level`, `due_at`, `deferred_until`, `completed_at` | PRD §9.3 + defer |
| `task_events` | `task_id`, `kind`, `payload_json`, `at` | append-only history (FR-02.6) |
| `daily_plans` | `local_date` (unique), `planning_note`, `reflection`, `energy` | FR-03.x |
| `daily_plan_items` | `plan_id`, `task_id`, `position`, `carried_from_date` | carry-forward without failure marks (FR-02.8) |
| `focus_sessions` | `task_id` (nullable), `objective`, `status`, `planned_ms`, `started_at`, `ended_at`, `accumulated_ms`, `last_resumed_at`, `end_reason` | PRD §9.4, timestamp based |
| `session_contexts` | `session_id`, `task_id`, `objective`, `progress`, `decisions`, `blockers`, `open_questions`, `next_action` | **append-only**; never updated (FR-06.3) |
| `distractions` | `session_id`, `text`, `reviewed_at`, `inbox_item_id` | FR-05.x |
| `notes` | `title`, `body_md`, `kind` (note/journal), `journal_date` | FR-07.x |
| `links` | `from_type`, `from_id`, `to_type`, `to_id` | note ↔ task/project (FR-07.3) |
| `reminders` | `target_type`, `target_id`, `fire_at`, `category`, `delivered_at`, `dismissed_at` | FR-08.x |
| `settings` | `key`, `value_json` | replaces the in-memory settings stub |
| `blocked_websites` | `domain`, `category`, `enabled`, `position` | replaces the in-memory list stub; seeded once with the existing social / news / video defaults |
| `change_log` | `entity`, `entity_id`, `op`, `version`, `at`, `synced_at` | written by repositories in the same transaction; unused until Phase 4 |
| `search_index` | FTS5 virtual table over tasks, notes, contexts, journal, projects | rebuildable (PRD §11.3) |

**Migrations:** numbered SQL files in `src-tauri/migrations/NNNN_name.sql`, embedded with
`include_str!`, applied in order inside a transaction, tracked by `PRAGMA user_version`. A test opens a
fixture database for every past version and migrates it to the latest (PRD §11.3).

**Contracts:** `contracts/schemas/<entity>.schema.json` is the source of truth for field names and
enums. A test checks that the Rust structs serialize to valid documents against these schemas, and the
Android app (Phase 3) uses the same check.

---

## 4. Phases

The order matters more than the dates. Each phase ends with something usable every day, and with
CLAUDE.md updated (commands table, key files, outstanding TODOs).

### Phase 0 — Foundation (≈ 1 week) — ✅ done

Built as planned, with three changes:

- `0001_init.sql` creates only the tables Phase 0 uses (`settings`, `blocked_websites`). Each phase
  adds its own tables in a new migration, so the schema follows real use (see DATA_MODEL.md).
  `change_log` arrives with the first syncable entity in Phase 1.
- No `Clock` trait yet: repository functions take `now` as an argument, which gives tests the same
  control. The focus state machine (Phase 2) introduces a clock.
- The defaults stay the existing curated list. `data/default-blocklist.json` blocks messaging apps
  (WhatsApp, Signal, Telegram) by default, which is a product decision to make separately.

Goal: the app launches as Chitta with real persistence and the new navigation shell. Blocking still works.

1. **Rename to Chitta** ✅ (done: identifiers, bundle ID `tech.tanay.chitta`, daemon paths, packaging,
   CI, docs. The hosts file code still removes blocks written with the old `Free Mind` markers.)
2. **Docs:** ✅ add `docs/PRD.md` (the requirements doc as Markdown), `docs/ARCHITECTURE.md`,
   `docs/DATA_MODEL.md`, and `docs/ADR/0001-tauri-not-wails.md`, `0002-sqlite-rusqlite.md`,
   `0003-ulid-ids-and-tombstones.md`, `0004-blocking-is-optional.md`.
3. **SQLite layer:** ✅ `db/` module with connection setup (WAL, foreign keys on), migration runner,
   `0001_init.sql` with every table above, repository traits, and a `Clock` trait.
4. **Device ID:** ✅ generate a ULID on first run and store it in `settings`.
5. **Replace stubs:** ✅ `load/save_settings` and `load/save_blocked_websites` read and write SQLite.
   Closes the "persist the website list and settings" TODO.
6. **Command conventions:** ✅ `Result<T, String>` everywhere, `commands/` module split,
   `frontend/src/lib/api/` split per service.
7. **Navigation shell:** ✅ routes `/` (Home), `/focus`, `/tasks`, `/memory`, `/insights`, `/settings`
   with a keyboard-navigable sidebar (`g h`, `g f`, `g t`, … and visible focus rings). Move the current
   Websites tab and block modes into Settings → Distraction blocking, off by default.
8. **Design tokens:** ✅ extend `docs/COLORS.md` with calm, non-red status colors (no "failure red" for
   overdue or unfinished; PRD §7.2), type scale, and a reduced-motion preference.
9. **Daemon only on demand:** ✅ don't run `connect_to_daemon` and install at startup; run them when
   blocking is first turned on.

Done when: app restarts keep settings and the block list; migrations test passes; all existing
blocking flows still work from Settings.

### Phase 1 — External brain (≈ 2 weeks) — ✅ done

Built as planned. Details worth knowing:

- Due, defer and journal dates are local calendar days (`due_date`, not the PRD's `due_at`
  timestamp): a due *day* shouldn't shift with time zones. The frontend sends today's date.
- Without daily planning (Phase 3), **Today** means: doing, due today or earlier, or deferred
  until today or earlier. Phase 3 adds the chosen priorities on top.
- `change_log` and the search index are maintained by SQL triggers, so no write path can forget
  them. Rebuilding the index is tested to give the same results as the live one.
- Undo covers completing, archiving and deleting tasks, deleting notes, archiving inbox items and
  archiving projects. Turning an inbox item into a task opens the task so a next action can be
  added right away.
- Task and project pages use query parameters (`/tasks?task=…`) rather than dynamic routes,
  because the pages are prerendered for the Tauri webview.

Goal: an offline task and memory system the user can use every day.

| Work | Requirements |
|------|--------------|
| `capture` service + **Quick Capture** modal (in-app `Ctrl/Cmd+K`), type picker defaulting to "task", only title required, Enter saves | FR-01.1–01.4, 01.6 |
| **Inbox view** with process actions: → task, → note, → project, → archive (single-key shortcuts) | FR-01.5 |
| Tasks: create/edit/complete/defer/archive, `next_action` field shown prominently, optional project/due/priority/estimate/energy/interest | FR-02.1–02.5 |
| Projects and areas CRUD, project page listing tasks and notes | FR-02.2 |
| Views: **Today, Upcoming, Inbox, Backlog**; completed tasks kept and viewable | FR-02.6–02.7 |
| `task_events` written on every state change (history) | FR-02.6 |
| Notes: Markdown editor (plain `textarea` + preview first; no heavy editor yet), link to tasks/projects | FR-07.1, 07.3 |
| Daily journal: one note per local date, opened from Memory and Home | FR-07.2 |
| FTS5 search across tasks, notes, projects, journal; global search box (`/`); "Rebuild index" in Settings | FR-07.4–07.5 |
| Export: Markdown (notes, journal) + JSON (everything), to a folder picked by the user | FR-07.6 |
| Undo toast for complete/archive/delete (soft delete via `deleted_at`) | PRD §7.2 |

Done when: a capture made offline is in the inbox after restart; it takes no more than two interactions
after opening Quick Capture; search finds a word from a note, a task and a journal entry; export
produces files that open in any Markdown editor.

### Phase 2 — Focus engine and resume (≈ 2 weeks) — **first milestone: Capture to Resume** — ✅ built

Built as planned, apart from these points:

- The state machine is `src-tauri/src/focus.rs` (there is no `domain/` folder yet). Repositories
  are in `db/focus.rs` and the deadline thread is in `timer.rs`.
- A session can be about a task or a free-text objective. Only contexts that belong to a task go
  into search, under that task's id, so a search hit opens the task.
- When the planned time runs out, the session keeps running. Rust sends a notification and the
  Focus screen says "Time's up" in the calm attention colour. The user ends it with Done, which
  leads to the wrap-up: the context form, the parked-thought review, and "the whole task is
  finished". Nothing ends without the user.
- On restart, an open session's elapsed time includes the time Chitta was closed (wall clock).
  The prompt shows that time. "End it" records the session as `interrupted`.
- The Timer and Pomodoro block modes are removed. Focus has presets of 10, 25 (Pomodoro), 50
  and 90 minutes, plus custom and open-ended, and a "Block distracting websites until the
  session ends" option when blocking is set up. Pomodoro breaks are not prompted yet; that moves
  to Phase 6 with the other focus enhancements.
- The workflow tests for 14.1–14.3 are Vitest browser tests against an in-memory fake of the
  commands (`lib/testing/fake-api.ts`), not Playwright. Kill and restart is covered by a Rust
  test that reopens the database file. The real-app check with `kill -9` stays on the manual
  release checklist.

Goal: the PRD's first end-to-end acceptance test (§16): *capture task → assign project → define next
action → start session → save context → retrieve resume card*, surviving a restart.

1. **Focus state machine** (`domain/focus.rs`), pure and clock-injected:

   ```
   Idle → Running ⇄ Paused → Ended(completed | stopped | interrupted)
   elapsed = accumulated_ms + (now − last_resumed_at if Running)
   ```

   Every transition is written to `focus_sessions` before the UI updates (FR-04.4–04.6). Elapsed time
   is computed from wall-clock timestamps; a monotonic clock is used only for the in-process tick, so
   sleep or suspend doesn't make the timer drift.
2. **Restart recovery:** at startup, a session still `Running` or `Paused` shows a "Pick up where you
   left off?" prompt: resume, or end it with context.
3. **Focus screen:** one task, its next action, the timer, Pause / Stop / Done, and the distraction
   catcher. Nothing else (PRD §7.2). Presets: 10, 25, 50, 90 min, plus custom and open-ended (FR-04.3).
4. **Distraction catcher:** a field on the focus screen plus a shortcut. Saves to `distractions` and
   returns focus to the timer; URLs are stored as text and never opened (FR-05.x). Review list at the
   end of the session: send each to the inbox or dismiss.
5. **Session context form** on pause/stop/end: progress, decisions, blockers, open questions, next
   action. All optional and pre-filled from the last context. Saving appends a new `session_contexts`
   row (FR-06.1–06.3). The task's `next_action` is updated from it.
6. **Resume card** on task open, on Home and in the restart prompt: last progress, next action,
   unresolved questions and blockers, time since last session. Editable, and an edit appends a new
   revision (FR-06.4–06.6).
7. **Timer in Rust:** the end-of-session deadline is scheduled in Rust, so the notification fires even
   when the window is hidden (PRD §6.1). Add `tauri-plugin-notification` here for completion and optional
   break prompts (FR-04.7, FR-08.1).
8. **Replace the old modes:** the Timer and Pomodoro block modes become focus-session presets. Free and
   Schedule stay under Distraction blocking until Phase 5.

Done when: the four PRD scenarios 14.1–14.3 pass as Playwright tests against the dev build, and killing
the app mid-session (`kill -9`) then relaunching restores the session with the correct elapsed time.

### Phase 3 — Daily planning, low energy, reminders (≈ 1 week, desktop) — ✅ built

Built as planned, apart from these points:

- **Plan my day** is on Home. A day holds up to five priorities, and the copy suggests three. Chosen
  priorities join the Today view. Reordering works by drag, or with up/down buttons for keyboard use.
- **Carry-over:** the open priorities from the last planned day appear under "Still open"
  ("From yesterday"). They are offered again, not added automatically, and nothing records them as
  missed.
- **Suggestions** are ranked in Rust (`db/planning.rs`) on these factors: due date, already started,
  priority, a project with activity this week, small size and interest. Each suggestion shows its
  reasons in plain words. "Not today" swaps a suggestion for the next one.
- **Low energy** keeps only small steps: an estimate of 15 minutes or less, or a written next
  action. It weights interest more. On Home it hides the counts and blocking panels and shows only
  one resume card. On Focus it starts with the 10-minute preset.
- **Reflection** is offered on Home after a set time (17:00 by default) on days with a plan. "Not
  today" hides it for that day. Planning notes and reflections are searchable, and the journal
  shows each day's plan.
- **Reminders** are attached to tasks. `scheduler.rs` checks every 30 seconds against the wall
  clock, so a reminder missed while Chitta was closed fires once at the next start. Reminders for
  tasks that are already done are skipped. Due dates give one note around 09:00 on days something
  is due, not one per task.
- **Notification settings:** each kind can be turned off in Settings (focus end, reminders, due
  today, reflection). A kind that's turned off still marks its notices as delivered, so turning it
  back on doesn't release a backlog.
- Scenario 14.4 is a Vitest browser test against the in-memory fake
  (`components/planning/low-energy.svelte.spec.ts`).


The PRD puts planning in the MVP but no phase covers it, so it gets its own phase before Android:

| Work | Requirements |
|------|--------------|
| **Plan my day** on Home: pick up to 3–5 priorities, short planning note; unfinished items from yesterday shown as "carried over", without failure marks | FR-03.1, 03.4, FR-02.8 |
| Suggestions ranked by due date, priority, active project and optional energy/interest; drag to reorder, swap a suggestion | FR-03.2–03.3 |
| No time-slotting or timetable | FR-03.5 |
| **Energy picker** (low / medium / high, optional, can be skipped): low narrows suggestions to small tasks (≤ 15 min estimate or with a next action) and hides secondary panels | FR-03.6, PRD §7.3 |
| End-of-day reflection prompt (optional, dismissible, never repeated the same day) | FR-03.4, FR-08.4 |
| Reminders: user-defined and due-date, scheduled in Rust, re-armed at startup; categories turned on/off independently in Settings | FR-08.2–08.5 |
| Copy review: plain language, no streaks, no shame (PRD §7.2) | |

Done when: scenario 14.4 (low-energy day) passes.

### Phase 4 — Android companion (≈ 2 weeks) — ✅ built

Built with Tauri v2 Android instead of Kotlin + Compose (ADR 0005, resolving D2 and D3): the same
crate, database code and Svelte UI run on the phone, and Kotlin covers only what needs the system.

- **Project:** `src-tauri/gen/android` is generated once by `tauri android init` and then committed
  and edited (Kotlin, manifest, resources, signing). Desktop-only modules (`daemon`, `hosts`,
  `install`, `ipc`, `tray`) are `#[cfg(desktop)]`; the blocking commands answer "only on desktop"
  on phones, and the UI hides blocking there (`lib/platform.ts`).
- **Phone layout:** below the `md` breakpoint a top bar (search, settings) and bottom tabs (Home,
  Tasks, Capture, Focus, Memory) replace the sidebar, and lists and details show one at a time.
  Android Back closes an open sheet before it leaves the page.
- **Native parts** (`ChittaPlugin`, Kotlin, called from `mobile.rs`):
  - share sheet target: shared text goes straight to the inbox;
  - Quick Settings tile "Capture", and a "Capture a thought" action on the focus notification;
  - home-screen widget with today's priorities and a capture button;
  - an ongoing notification with a chronometer while a session runs, and the "time's up" alarm;
  - reminders handed to `AlarmManager`, so they fire with Chitta stopped and are re-armed after a
    restart. Delivered ids come back to Rust on the next sync and are marked in the database.
- **Changed from the plan:** the running session is an ongoing notification, not a foreground
  service. The database already survives the process being killed, and the deadline is an alarm,
  so nothing needs to stay alive (and Play's special-use review is avoided). Exact alarms need the
  user's permission on Android 14+; until it's granted, Settings says reminders may be a few
  minutes late and links to the system screen.
- **Not yet:** export from Android (no folder picker), the "due today" note while Chitta isn't
  running, and an `android` job in CI (the release workflow builds the APK/AAB).

Original plan:


1. **Spike first (2 days):** Tauri v2 Android build of the existing Svelte UI against a Kotlin Compose
   shell. See open decision D2. The rest of this phase assumes Kotlin + Compose + Room, as the PRD
   recommends.
2. `android/` Gradle project: Room schema generated from the same `contracts/schemas` (tested against
   them), the same ULID IDs and the same metadata columns.
3. Screens: Quick capture, Inbox, Today/plan, Task detail with resume card, Focus controls, Journal entry.
4. Share-sheet target → inbox item; notification action "Capture"; Quick Settings tile "Capture";
   home-screen widget with today's priorities and a capture button (FR-01.1, PRD §6.2).
5. Focus session as a foreground service with an ongoing notification (pause/resume/stop); deadline via
   `AlarmManager.setExactAndAllowWhileIdle` with fallback when the exact-alarm permission is denied;
   state persisted on every transition (PRD §15 Android background limits).
6. CI: `android` job running unit tests + `assembleDebug`; release job builds an APK/AAB (signing secrets
   optional, like the others).

Done when: the user can capture offline on Android and the reliability tests in PRD §14.6 for Android
(background/resume during a session) pass.

### Phase 5 — Synchronisation (≈ 2 weeks)

Only start this once Phases 1–3 have been used daily for at least two weeks and the data model has
stopped changing (PRD §10.3).

1. `contracts/openapi/sync.yaml`: `POST /devices` (register), `POST /changes` (push), `GET /changes?cursor=`
   (pull). Payloads validated against the entity schemas (PRD §11.2).
2. `services/sync/`: small self-hostable server (SQLite on the server too), TLS required, per-device
   token. Docker image + one binary.
3. Client sync engine (desktop and Android): reads unsynced `change_log` rows, pushes, pulls by cursor,
   retries with backoff, never blocks local writes (PRD §10.1).
4. Conflict policy:
   - Scalar fields (status, priority, due date): per-field version; a concurrent edit to the same field
     is a conflict, an edit to different fields merges.
   - Notes and journal bodies: both versions kept as revisions, shown in a "Needs your choice" list.
   - Session contexts, task events, distractions: append-only, so no conflicts.
   - Deletions: tombstones, kept long enough to reach every registered device.
5. Credentials in the OS keychain (`keyring` crate; Android Keystore), never in SQLite (PRD §11.2).
6. Sync status in Settings: last sync, pending changes, conflicts.

Done when: scenario 14.5 passes and a randomized offline-edit test (two simulated devices, many
operations) never loses an edit.

### Phase 6 — Focus enhancements and release (≈ 2–3 weeks)

| Work | Requirements |
|------|--------------|
| Global quick-capture shortcut (`tauri-plugin-global-shortcut`) opening a small always-on-top capture window, even with the main window hidden | FR-01.1, PRD §6.1 |
| Tray menu: Quick capture, current session (time left, pause/resume), Today's top priority, Open, Quit | PRD §6.1 |
| Launch at startup (`tauri-plugin-autostart`), off by default | PRD §6.1 |
| Blocking as an adapter: `BlockingAdapter` trait, hosts-file daemon as the first implementation, Android app blocking by overlay as the second ([plan](plans/android-app-blocking.md)); easy override (the existing unblock countdown). "Block during this session" already exists from Phase 2 | PRD §5.9 |
| Break prompts after a session (e.g. 5 min after a 25-minute Pomodoro), optional | FR-04.7 |
| Insights: focus history, sessions per day/week, weekly review (what moved, what carried over, open questions); descriptive only, no scores | PRD §7.1 |
| Backup and restore: SQLite online backup to a file, scheduled local backups, restore into a clean install tested in CI | PRD §11.2–11.3 |
| Accessibility pass: keyboard-only walkthrough of every core flow, screen reader labels, contrast check | PRD §12.2 |
| User docs: README rewritten around Chitta, backup/restore guide, privacy statement | |
| Choose the open-source licence (D6) before making the repo public | PRD §16 |

Done when: every item in the PRD §12.2 MVP release gate is checked.

---

## 5. Testing strategy

| Layer | Tool | Covers |
|-------|------|--------|
| Domain | `cargo test` with a fake clock | focus state machine, suggestion ranking, carry-forward, conflict merge |
| Persistence | `cargo test` on temp DBs | repositories, transactions, migrations from every fixture version, FTS rebuild equals the incremental index |
| Contracts | `cargo test` + `jsonschema` crate | Rust structs ⇄ `contracts/schemas` |
| UI components | Vitest browser (existing) | forms, keyboard handling, empty states, copy |
| Workflows | Playwright (existing) with a mocked `invoke` backed by an in-memory store | PRD scenarios 14.1–14.4, Capture to Resume |
| Real app | Manual checklist per release (later `tauri-driver` on Linux/Windows) | kill-and-restart during a session, restore a backup into a clean install, notifications with window hidden |
| Android | JUnit + Room in-memory tests, Compose UI tests | capture, focus service across backgrounding |
| Sync | Property-based test with two simulated devices | no lost edits, conflicts surfaced |

CI keeps the current per-platform Rust test step and adds the migration fixtures, the Playwright
workflow tests and (Phase 4) the Android job.

---

## 6. Open decisions

| # | Decision | Recommendation | Resolve by |
|---|----------|----------------|------------|
| D1 | Desktop stack (PRD says Wails + Go) | Keep Tauri v2 + Rust; record as ADR 0001 | Phase 0 |
| D2 | Android UI | ✅ Tauri v2 Android with Kotlin for the system parts (ADR 0005) | Phase 4 start |
| D3 | Android DB | ✅ The same Rust SQLite code as desktop (ADR 0005) | Phase 4 |
| D4 | Sync service language | Rust (`axum`) to share types and conflict logic with desktop | Phase 5 |
| D5 | Encryption at rest | OS disk encryption for now; revisit SQLCipher before sync ships | Before Phase 5 |
| D6 | Licence | Choose after a dependency review | Before the repo is public |
| D7 | Blocking default for existing users | Users who already used blocking keep it on; new installs start with it off | Phase 0 |
| D8 | AI assistant | Out of scope (PRD non-goal); later an opt-in provider abstraction | Post-MVP |

---

## 7. Risks specific to this codebase

| Risk | Mitigation |
|------|------------|
| Packaging matrix (~20 formats) slows every change | Don't move `frontend/`/`src-tauri/`; new plugins need checking on the release workflow's slowest targets (FreeBSD, Alpine musl) early in each phase |
| Old `tech.tanay.free-mind` daemon left on machines that ran pre-rename builds | Its paths and socket differ from the new ones, so it runs harmlessly unused; the uninstall commands in CLAUDE.md with the old names remove it. The hosts code already strips old-marker blocks |
| `rusqlite` bundled SQLite + FTS5 on every target | Use the `bundled` feature (compiles SQLite in, FTS5 included) so no system library is needed |
| Rewriting Home breaks the existing blocker | Phase 0 moves blocking intact into Settings before Home is redesigned |
| Scope creep (PRD §15) | Nothing from Phase 5+ starts until the Capture to Resume milestone is used daily for two weeks |

---

## 8. Immediate next steps

1. Commit the rename; rename the GitHub repository to `chitta` (links in the repo already point there;
   GitHub redirects the old URL).
2. Phase 0 items 2–5: docs/ADRs, SQLite layer with `0001_init.sql`, device ID, replace the stubs.
3. Phase 0 items 6–9: navigation shell, blocking moved to Settings.
4. Build the Phase 1 + 2 vertical slice for one task end to end before widening any view.
