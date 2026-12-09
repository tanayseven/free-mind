# Architecture

How the desktop app is put together. The product requirements are in [PRD.md](PRD.md), the
phased plan in [ROADMAP.md](ROADMAP.md), and the database in [DATA_MODEL.md](DATA_MODEL.md).
Decisions and their reasons are recorded in [ADR/](ADR/).

## Processes

```
Chitta app (user privileges)                         Blocking helper (root / LocalSystem)
┌───────────────────────────────────────────┐        ┌──────────────────────────────┐
│ Svelte UI (webview)                       │        │ same binary, `--daemon`      │
│   ↓ invoke / events                       │        │ writes the hosts file only   │
│ Tauri commands  (src-tauri/src/commands/) │  IPC   │ (src-tauri/src/daemon.rs)    │
│   ↓                                       │ ─────▶ │                              │
│ Modules: blocking, db, tray, …            │ socket │                              │
│   ↓                                       │        └──────────────────────────────┘
│ SQLite  (app data dir / chitta.db)        │
└───────────────────────────────────────────┘
```

- The **app** owns all user data. Its database lives in the OS app data directory
  (`~/Library/Application Support/tech.tanay.chitta/chitta.db` on macOS,
  `~/.local/share/tech.tanay.chitta/` on Linux, `%APPDATA%\tech.tanay.chitta\` on Windows).
- The **helper** is only needed for distraction blocking, which is opt-in. It never opens the
  database. It is installed the first time the user turns blocking on (see CLAUDE.md, Daemon install).

## Layers in the app

| Layer | Where | Rules |
|-------|-------|-------|
| UI | `frontend/src/routes/`, `frontend/src/lib/components/` | One route per destination (Home, Focus, Tasks, Memory, Insights, Settings). App-wide state lives in `*.svelte.ts` stores (`blocking`, `appearance`, `focus`, `plan`), not in pages. |
| Bindings | `frontend/src/lib/api/` | One typed wrapper per command, one file per area. |
| Commands | `src-tauri/src/commands/` | Thin: read Tauri state, call a module, return `Result<T, String>`. Commands that wait on the helper or an admin prompt are `async`. |
| Modules | `src-tauri/src/*.rs` | Logic, independent of Tauri where possible so it can be unit tested. |
| Persistence | `src-tauri/src/db/` | One connection behind a mutex (`Db::with`). Multi-step writes use a transaction. Repositories take `now` as an argument, so tests control time. |

## Conventions

- **Errors:** every command returns `Result<T, String>`; the frontend sees a rejected promise
  with a readable message.
- **Time:** stored as UTC RFC 3339 with milliseconds (`db::now()`), shown in local time.
- **IDs:** ULIDs, generated where the row is created.
- **Deletion:** syncable rows are tombstoned (`deleted_at`), not deleted.
- **Background work** (timers, reminders) runs in Rust so it keeps going while the window is
  hidden. The window only hides on close; the app quits from the tray. The focus deadline is
  `timer.rs`: a thread that wakes every 15 s to compare the wall clock with the deadline, so a
  laptop asleep at the deadline notifies on wake. Every session transition reschedules it.
  Reminders work the same way: `scheduler.rs` checks every 30 s and delivers what is due through
  `db::reminders::collect`, which marks each notice delivered so nothing repeats.
- **Focus time** is never counted by a ticking timer. Sessions store timestamps, and elapsed time
  is worked out from them (`focus.rs` in Rust, `lib/focus.ts` for the face that ticks each
  second), so a crash, sleep or `kill -9` loses nothing. At startup an open session shows the
  "Pick up where you left off?" prompt.
- **Capture and search:** `Cmd/Ctrl+K` opens Quick Capture from anywhere (it saves to the inbox),
  `/` opens search. Lists and badges reload after any write through the `changes` counter
  (`lib/changes.svelte.ts`). Undoable actions show a toast with Undo (`lib/toast.svelte.ts`).
- **Markdown** is rendered with `marked` and sanitised with DOMPurify (`lib/markdown.ts`), since
  pasted text can carry HTML and the webview can call into the app.
- **Navigation:** `g` then a key opens a destination (`g h` Home, `g f` Focus, `g t` Tasks,
  `g m` Memory, `g i` Insights, `g s` Settings). The tray can open a page by emitting a
  `navigate` event with the path.
