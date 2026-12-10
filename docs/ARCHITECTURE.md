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

## Android

The same crate builds for Android (ADR 0005). `#[cfg(desktop)]` removes the daemon, hosts file,
installer, IPC and tray; the blocking commands still exist on phones and answer "only on desktop".
The frontend checks `isMobile` (`lib/platform.ts`) to hide blocking and to switch to the phone
layout (top bar and bottom tabs below the `md` breakpoint).

Android stops apps in the background, so anything that must happen while Chitta isn't running is
handed to Kotlin (`src-tauri/gen/android/app/src/main/java/tech/tanay/chitta/`):

```
Rust (mobile.rs)  ── run_mobile_plugin ──►  ChittaPlugin.kt ──► Native.kt
  follow_focus        startFocus / stopFocus      ongoing notification + deadline alarm
  sync_device         takeDelivered               reminder ids delivered since last sync
                      scheduleReminders           AlarmManager, mirrored in SharedPreferences
                      updateWidget                PrioritiesWidget
  take_launch_action  takeLaunchAction            share sheet, Capture tile, widget, notification
```

- **Reminders:** on Android `scheduler.rs` sends only the "due today" note; `AlarmReceiver`
  delivers reminders, and `BootReceiver` re-arms them after a restart or update. The frontend
  calls `sync_device` after every change and whenever the app comes back to the foreground, which
  records what Kotlin delivered and hands it the reminders still waiting.
- **Focus:** each session transition calls `mobile::follow_focus`, which shows or removes the
  ongoing notification and sets the "time's up" alarm. The Rust timer thread still emits
  `focus-due` but leaves the notification to Kotlin.
- **Launch actions:** Kotlin stores why the app was opened; the frontend takes it on start and on
  returning to the foreground, then opens Quick Capture or Focus, or saves shared text to the inbox.

Build with `make android-debug` (or `android-dev` for hot reload). The Tauri CLI used must be the
frontend's (`frontend/node_modules/.bin/tauri`), the same one Gradle calls back into.
