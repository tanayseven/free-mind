# Chitta — CLAUDE.md

## Project Overview

**Chitta** is a cross-platform desktop and Android app being built into an "ADHD operating system" for focus, planning, memory and task management (`docs/PRD.md`, plan in `docs/ROADMAP.md`). Today it has quick capture and an inbox, tasks with next actions, projects and areas, Markdown notes, a daily journal, offline full-text search, export, focus sessions with a distraction catcher and resume cards, daily planning with an optional energy level and reflection, reminders, and optional distraction blocking (desktop only). On Android it adds a share target, a Quick Settings capture tile, a priorities widget, and notifications that work with the app stopped.

**Key traits:** local-first, offline, zero data collection. Data lives in a SQLite file in the app data directory. Distraction blocking is opt-in: it edits the system hosts file through a privileged helper daemon, installed with a single admin prompt the first time the user turns blocking on.

Deeper docs: `docs/ARCHITECTURE.md`, `docs/DATA_MODEL.md`, `docs/ADR/`, `docs/COLORS.md` (colour tokens and the no-shame usage rules).

---

## Architecture

```
Frontend (SvelteKit / TypeScript / Tailwind)
    ↓ Tauri `invoke` (frontend/src/lib/api/)
src-tauri (Rust, user privileges)
    ↓ #[tauri::command] handlers (src-tauri/src/commands/)
    ├─ SQLite in the app data dir (src-tauri/src/db/)
    ↓ JSON lines over a local socket (src-tauri/src/ipc.rs), blocking only
Daemon (same binary with `--daemon`, root / LocalSystem)
    ↓ writes the hosts file (src-tauri/src/hosts.rs)
```

- **Frontend**: SvelteKit built as a static SPA (`@sveltejs/adapter-static`), served inside the native webview. A sidebar layout (`routes/+layout.svelte`) with routes Home `/` (plan my day, priorities, reflection, resume cards), `/tasks` (inbox, views, projects; `?view=`, `?project=`, `?task=` select what's shown), `/memory` (notes and journal; `?note=`, `?tab=journal&date=`), `/focus` (setup, running session, wrap-up; `?task=` preselects a task), `/insights` (placeholder until its phase), and `/settings` + `/settings/blocking`. Pages are prerendered, so state lives in query parameters rather than dynamic routes; `lib/navigate.ts` opens a page with a query. `g` then a key (`h f t m i s`) jumps between them (`lib/navigation.ts`), `Cmd/Ctrl+K` opens Quick Capture and `/` opens search. Writes bump `lib/changes.svelte.ts` so lists reload; undoable actions show a toast (`lib/toast.svelte.ts`). App-wide state is in rune stores: `lib/blocking.svelte.ts` (helper phase, blocking state, website list, polling), `lib/focus.svelte.ts` (open session, ticking face, wrap-up, restart prompt), `lib/plan.svelte.ts` (today's plan, energy, notification preferences) and `lib/appearance.svelte.ts` (theme).
- **Rust backend** (`src-tauri/`): commands in `commands/` are thin and return `Result<T, String>`. `db/` holds the database (`Db::with`, migrations, repositories); `blocking.rs` decides what to block and whether blocking is on.
- **Database** (`src-tauri/src/db/`): `chitta.db` in the app data dir (`~/Library/Application Support/tech.tanay.chitta/` on macOS). Migrations are `src-tauri/migrations/NNNN_*.sql`, tracked with `PRAGMA user_version`; never edit one that has shipped. Syncable tables carry `id` (ULID), `created_at`, `updated_at`, `deleted_at` (tombstone), `device_id`, `version`. See `docs/DATA_MODEL.md`.
- **Focus** (`src-tauri/src/focus.rs`, `db/focus.rs`, `timer.rs`): a pure state machine (running ⇄ paused → ended) over timestamps, so elapsed time survives sleep and crashes. Each transition is saved before the UI shows it. `timer.rs` sends the "time's up" notification (`tauri-plugin-notification`) from Rust, so it works with the window hidden. Session contexts are append-only; the newest one for a task is its resume card.
- **Planning and reminders** (`db/planning.rs`, `db/reminders.rs`, `scheduler.rs`): one plan per local date with up to five priorities, plus suggestions ranked in Rust. Low energy keeps only small steps. `scheduler.rs` delivers reminders and the once-a-day "due today" note on a 30 s wall-clock tick, respecting the notification preferences. On the same tick `nudge.rs` sends a "drifted off" nudge ("3 tasks are waiting for you today") when no focus session is running, today has open tasks, and nothing has moved for `nudgeAfterMinutes` (default 5): no task finished, no session started, paused or ended. It repeats at most once per interval.
- **Tray** (`src-tauri/src/tray.rs`): status bar / system tray icon (lit logo while a focus session runs, dim otherwise) with a menu (blocking status, Start Blocking, Stop Blocking…, Open, Quit). Closing the window only hides it; the app keeps running until Quit. "Stop Blocking…" opens the blocking settings instead of stopping, so the unblock countdown can't be bypassed; so does Start Blocking while blocking is turned off. It opens a page by emitting a `navigate` event with the path.
- **Android** (`src-tauri/src/mobile.rs`, `src-tauri/gen/android/`): the same crate and UI (ADR 0005). Desktop-only modules are `#[cfg(desktop)]`, and `lib/platform.ts` (`isMobile`) hides blocking and switches to the phone layout. Kotlin in `gen/android/app/src/main/java/tech/tanay/chitta/` (`ChittaPlugin` → `Native`) shows the focus notification, delivers reminders through `AlarmManager` (re-armed by `BootReceiver`), feeds `PrioritiesWidget`, runs `CaptureTileService` and records share/tile launches. Rust reaches it with `run_mobile_plugin`; `sync_device` runs after every change and on returning to the foreground. `gen/android` is committed and hand-edited; `gen/android/app/src/main/java/.../generated/` is not. See `docs/ARCHITECTURE.md` → Android.
- **Daemon** (`src-tauri/src/daemon.rs`): the app binary started with `--daemon` by launchd (macOS), systemd (Linux) or the Windows service manager. It is the only thing that writes the hosts file, and it re-validates every domain.

### Daemon install

`install::install()` (`src-tauri/src/install.rs`) copies the running executable to an admin-only location and registers it as a boot-time service, behind one elevation prompt (`osascript` / `pkexec` / UAC). When blocking is on, `connect_to_daemon` byte-compares the installed copy with the running exe. A mismatch (app update or dev rebuild) makes the frontend reinstall it, which shows the prompt again.

- **AppImage:** the daemon is a copy of the AppImage itself (`$APPIMAGE`), not the inner binary, which needs the bundled libraries. Every service definition sets `APPIMAGE_EXTRACT_AND_RUN=1` so it runs as root without FUSE.
- **Linux init system:** the elevated script detects what is running: systemd (`/run/systemd/system`), else OpenRC (`openrc-run`), else runit (`/etc/sv` + `/var/service`), else Slackware rc (`/etc/rc.d/rc.M`).
- **Package-managed daemon:** if `/etc/chitta/managed-daemon` exists (the NixOS module writes it), the app treats the daemon as installed and current, and only pings it.
- **macOS `.pkg`:** its `postinstall` installs the daemon at install time, so the app skips its own prompt.

| OS | Binary | Service | Socket |
|----|--------|---------|--------|
| macOS | `/Library/PrivilegedHelperTools/tech.tanay.chitta.daemon` | `/Library/LaunchDaemons/tech.tanay.chitta.daemon.plist` | `/var/run/tech.tanay.chitta.sock` (mode 0600, owned by installing user) |
| Linux | `/usr/local/libexec/chitta/chitta-daemon` | `chitta-daemon` (systemd unit, OpenRC `/etc/init.d`, runit `/etc/sv`, or Slackware `/etc/rc.d/rc.chitta-daemon`) | `/run/tech.tanay.chitta.sock` (same) |
| FreeBSD | `/usr/local/libexec/chitta/chitta-daemon` | `/usr/local/etc/rc.d/chitta_daemon` (`daemon(8)`) | `/var/run/tech.tanay.chitta.sock` (same) |
| Windows | `C:\Program Files\Chitta\chitta-daemon.exe` | `ChittaDaemon` service | `\\.\pipe\tech.tanay.chitta` (authenticated users) |

Uninstall:

```bash
# macOS
sudo launchctl bootout system/tech.tanay.chitta.daemon
sudo rm /Library/LaunchDaemons/tech.tanay.chitta.daemon.plist /Library/PrivilegedHelperTools/tech.tanay.chitta.daemon
# Linux (systemd)
sudo systemctl disable --now chitta-daemon && sudo rm /etc/systemd/system/chitta-daemon.service /usr/local/libexec/chitta/chitta-daemon
# Linux (OpenRC)
sudo rc-service chitta-daemon stop; sudo rc-update del chitta-daemon; sudo rm /etc/init.d/chitta-daemon /usr/local/libexec/chitta/chitta-daemon
# Linux (runit)
sudo rm /var/service/chitta-daemon; sudo rm -r /etc/sv/chitta-daemon /usr/local/libexec/chitta/chitta-daemon
# Linux (Slackware): also delete the rc.chitta-daemon line from /etc/rc.d/rc.local
sudo /etc/rc.d/rc.chitta-daemon stop; sudo rm /etc/rc.d/rc.chitta-daemon /usr/local/libexec/chitta/chitta-daemon
# FreeBSD
sudo service chitta_daemon stop; sudo sysrc -x chitta_daemon_enable; sudo rm /usr/local/etc/rc.d/chitta_daemon /usr/local/libexec/chitta/chitta-daemon
# Windows (admin PowerShell)
Stop-Service ChittaDaemon; sc.exe delete ChittaDaemon; Remove-Item "C:\Program Files\Chitta" -Recurse
```

### Frontend ↔ Rust bindings

`frontend/src/lib/api/` wraps each Tauri command with a typed function (e.g. `CheckBlocking()` → `invoke('check_blocking')`), one file per area, re-exported from `#lib/api/index.ts`. A command's `Err` arrives as a rejected promise. External links are opened with `@tauri-apps/plugin-opener` (`BrowserOpenURL`).

Rust commands live in `src-tauri/src/commands/` and are registered in `src-tauri/src/lib.rs`:

| Command | Behaviour |
|---------|-----------|
| `connect_to_daemon` | Pings the daemon; errors when it is not installed / outdated / unreachable |
| `check_blocking` | Reads the hosts file for the Chitta block (no IPC; polled every 100ms) |
| `check_daemon_installed` | Whether the daemon binary exists at its install path |
| `install_and_start_daemon` | One-time elevated install; waits for the daemon to answer |
| `start_blocking` | Sends the enabled sites from the saved list (plus `www.` variants) to the daemon |
| `stop_blocking` | Asks the daemon to remove the block |
| `load_blocked_websites` | Saved list, one row per site; seeded once with social / news / video defaults |
| `save_blocked_websites(websites)` | Replaces the saved list (updates, inserts, tombstones) in one transaction |
| `load_settings` | `{ unblockWaiting, blockingEnabled }`; wait defaults to 30, blocking to on only if the daemon is installed |
| `save_settings(settings)` | Saves both settings |
| `capture`, `list_inbox`, `process_inbox_item(id, target)`, `unarchive_inbox_item` | Inbox: capture, list, sort into `task` / `note` / `project` / `archive`, undo archive |
| `list_tasks(view, today)`, `list_project_tasks`, `task_counts(today)`, `get_task`, `create_task`, `update_task`, `set_task_status`, `defer_task`, `set_task_archived`, `delete_task`, `restore_task`, `task_history` | Tasks. `today` is the frontend's local date |
| `list_projects`, `get_project`, `create_project`, `update_project`, `set_project_status`, `set_project_archived`, `list_areas`, `create_area`, `rename_area`, `archive_area` | Projects and areas |
| `list_notes`, `get_note`, `create_note`, `update_note`, `delete_note`, `restore_note`, `get_journal`, `save_journal`, `list_journal`, `link_note`, `unlink_note`, `note_links`, `linked_notes` | Notes, journal, note ↔ task/project links |
| `active_session`, `start_session(input)`, `pause_session(id)`, `resume_session(id)`, `end_session(id, reason, completeTask)` | Focus sessions; one open at a time. Transitions reschedule the Rust deadline |
| `save_context(input)`, `task_contexts(taskId)`, `resume_card(taskId)`, `recent_resume_cards(limit)` | Session context (append-only; sets the task's next action) and resume cards |
| `catch_distraction(sessionId, text)`, `list_distractions(sessionId)`, `review_distraction(id, toInbox)` | Distraction catcher and end-of-session review |
| `get_plan(date)`, `set_plan_energy`, `set_plan_note`, `set_reflection`, `dismiss_reflection`, `add_priority(date, taskId, carriedFrom)`, `remove_priority`, `reorder_priorities(date, taskIds)`, `carry_over(date)`, `suggest_tasks(date, energy, limit)` | Daily planning; `date` is the local date |
| `create_reminder(taskId, fireAt, title)`, `task_reminders(taskId)`, `delete_reminder(id)` | Task reminders |
| `load_preferences`, `save_preferences(preferences)` | Notification kinds, reflection time, and the drift nudge (on/off, minutes) |
| `search(query, limit)`, `rebuild_search_index`, `export_data(dir)` | FTS5 search, index rebuild, Markdown + JSON export into a folder picked with `tauri-plugin-dialog` |
| `environment` | `{ platform, arch }` (platform mapped to Go's GOOS names) |
| `sync_device(date)`, `take_launch_action`, `alarm_access`, `open_alarm_settings(which)` | Android only (no-ops / `null` on desktop): sync alarms and widget, read why the app was opened, notification and exact-alarm permission |

### Icons

The source is `assets/logo/chitta.png`: two logos side by side on a dark background, dim ("off", left) and lit ("on", right). `make icons` (`scripts/generate-icons.sh`, needs ImageMagick 7) cuts them out with transparent backgrounds and regenerates everything:

| Use | Logo |
|-----|------|
| App bundle icons (all platforms), favicon | lit, on a dark rounded square |
| Android launcher (adaptive) | lit on `#040014`; legacy icons as the bundle |
| Tray/window (`icons/status/focus.png`) while a focus session is running | lit |
| Tray/window (`icons/status/idle.png`) otherwise, including paused | dim |
| Android status bar and Quick Settings tile (`ic_stat_chitta`) | dim logo's outline in white |

The tray icon is set from Rust (`timer.rs` → `tray::show_focus`) on every session transition and at startup.

---

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Backend | Rust (edition 2021), Tauri v2 |
| Frontend | Svelte 5, SvelteKit 2, TypeScript 5 |
| Styling | Tailwind CSS 4 |
| Build tool | Vite 7 |
| Testing | Vitest, Playwright |
| Icons | Lucide Svelte |
| Toolchain | mise (Rust, Node, Tauri CLI) |

---

## Toolchain (mise)

All tools are managed by [mise](https://mise.jdx.dev) via `.mise.toml`:

```toml
[tools]
node = "25.6.1"
rust = "stable"
"npm:@tauri-apps/cli" = "latest"
```

```bash
mise install        # install Rust, Node, and the Tauri CLI
mise exec -- <cmd>  # run a command with the toolchain on PATH
```

Once mise is activated in your shell, `tauri`, `cargo`, and `npm` are available directly.

---

## Build & Run

```bash
make dev              # tauri dev — Vite hot reload + native window
make build            # tauri build — bundle the desktop app
make build-frontend   # build the Svelte static assets only
make icons            # regenerate app, tray, favicon and Android icons from assets/logo/chitta.png
make lint             # frontend lint + format check
make test             # frontend tests
make android-dev      # run on a device/emulator with hot reload
make android-debug    # debug APK for ARM64
make android-build    # release APK + AAB
make help             # list all targets
```

Frontend commands (run from `frontend/`):

```bash
npm run dev       # Vite dev server
npm run build     # static build → frontend/build
npm run check     # svelte-check type checking
npm run lint      # ESLint + Prettier
npm run test      # Vitest tests
```

---

## Releasing

`.github/workflows/release.yml` builds installers for every platform. It runs the Rust tests on each platform first.

| Platform | Formats | Built by |
|----------|---------|----------|
| macOS (universal) | `.dmg`, `.app.zip` | `build` job (`tauri-action`, `--target universal-apple-darwin`) |
| macOS (universal) | `.pkg` (installs the daemon too) | `macos-pkg` job: `pkgbuild` + `productbuild` with `packaging/macos-pkg/` |
| Linux (x64 + ARM64) | `.deb`, `.rpm`, `.AppImage`, `.tar.gz` | `build` job |
| Linux (x64 + ARM64) | `.pkg.tar.zst` (Arch) | `arch` job: repackages the `.deb` with `packaging/arch/PKGBUILD` in an `archlinux` container |
| Linux (x64 + ARM64) | `.snap` (classic) | `snap` job: repackages the `.deb` with `packaging/snap/snapcraft.yaml` |
| Linux (x64 + ARM64) | `.apk` (Alpine, musl) | `alpine` job: source build with `packaging/alpine/APKBUILD` in Docker |
| Linux (x64 + ARM64) | `.txz` (Slackware), `.xbps` (Void) | `linux-repack` job: repackages the `.deb` (`packaging/slackware/`, `packaging/void/`) |
| FreeBSD (x64) | `.pkg` | `freebsd` job: source build in a VM (`packaging/freebsd/package.sh`). Unofficial Tauri platform, so `continue-on-error`. |
| Windows (x64 + ARM64) | `.msi`, NSIS `.exe`, portable `.zip` | `build` job |
| Windows (x64 + ARM64) | `.msix` | `msix` job: packs `chitta.exe` with `packaging/msix/AppxManifest.xml` using `makeappx` |
| Windows | `.nupkg` (Chocolatey) | `chocolatey` job: `choco pack` on the filled-in manifest |
| NixOS / Nix | flake (`flake.nix`, `packaging/nix/`) | `nix` job: only checks that it builds |
| Android | `.apk` (sideload), `.aab` (Play Store) | `android` job: `tauri android build` in `src-tauri/gen/android` |
| Package managers | `package-manifests.zip` | `manifests` job: `scripts/generate-manifests.sh` fills in `packaging/` templates (Homebrew cask, winget, Scoop, Chocolatey, MacPorts, Solus, AUR `chitta` + `chitta-bin` with `.SRCINFO`, Gentoo overlay) |

The jobs after `build` use `gh release upload` to add their files to the same draft release. The package-manager manifests are submitted by hand, as are the `.snap` (Snap Store) and `.msix` (Microsoft Store).

`packaging/nix/package.nix` pins the npm dependencies' hash. When `frontend/package-lock.json` changes, the `nix` job fails and prints the new hash to paste in.

NixOS users add the flake input and enable the module:

```nix
imports = [ chitta.nixosModules.default ];
services.chitta = { enable = true; user = "alice"; };
```

#### Signing secrets

Signing is optional. Each secret is used only when set, and builds without them are unsigned.

| Secret | Used for |
|--------|----------|
| `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY` | Developer ID Application: signs the `.app` / `.dmg` (Tauri) |
| `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` | Notarizes the `.dmg` and `.pkg` |
| `MACOS_INSTALLER_CERT`, `MACOS_INSTALLER_CERT_PASSWORD`, `MACOS_INSTALLER_IDENTITY` | Developer ID Installer: signs the `.pkg` (`productsign`) |
| `WINDOWS_CERTIFICATE` (base64 PFX), `WINDOWS_CERTIFICATE_PASSWORD` | Signs the MSI, NSIS exe and MSIX |
| `MSIX_PUBLISHER` | MSIX `Publisher`: the certificate subject or Partner Center publisher ID (default `CN=Tanay PrabhuDesai`) |
| `ANDROID_KEYSTORE` (base64 JKS), `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD` | Signs the APK and AAB. Without them they're signed with a throwaway debug key: the APK installs, but a later signed build can't update it |
| `TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Also produces Tauri updater bundles (`.app.tar.gz`, `.sig`), for when `tauri-plugin-updater` is added |

1. Bump `version` in `src-tauri/tauri.conf.json` (and `src-tauri/Cargo.toml`), and merge to `main`.
2. Tag and push: `git tag v0.1.0 && git push origin v0.1.0`. The tag must equal `v` + the app version, or the workflow fails.
3. The workflow creates a **draft** GitHub release with all installers attached. Review it and publish.

Run it manually from Actions → Release → Run workflow to build without releasing (installers are uploaded as workflow artifacts).

**Nightly:** `.github/workflows/nightly.yml` runs at 02:00 UTC. If the app changed on `main` since the last nightly (`frontend/`, `src-tauri/`, `packaging/`, `assets/`, `scripts/`, `.mise.toml` or `release.yml`; docs don't count), it deletes the `nightly` pre-release and tag, creates them again at the new commit, and calls `release.yml` with `nightly: true`. That builds every platform into the published pre-release (no draft, no version-tag check, no package-manager manifests). Actions → Nightly → Run workflow with "force" rebuilds even without changes. Scheduled workflows only run from the default branch, so this builds `main`.

Until the signing secrets are added, builds are **unsigned**: macOS Gatekeeper and Windows SmartScreen warn on first launch. An unsigned MSIX can't be installed normally. Until it's signed (the manifest `Publisher` must match the certificate subject) or submitted to the Microsoft Store, it only installs with Developer Mode on: `Add-AppxPackage -AllowUnsigned <file>.msix`. The Alpine `.apk` is signed with a throwaway key, so install it with `apk add --allow-untrusted`. Install the `.snap` with `snap install --dangerous --classic`.

Uninstalling the app through most package managers (MSIX, `pacman -R`, etc.) leaves the daemon service installed. Remove it with the uninstall commands under **Daemon install**. Exceptions: the Homebrew cask and the Chocolatey package remove the daemon on uninstall.

---

## Key Files

| File | Role |
|------|------|
| `src-tauri/src/lib.rs` | Tauri app setup: opens the database, tray, command registration |
| `src-tauri/src/commands/` | Command handlers (`app`, `blocking`, `settings`, `inbox`, `tasks`, `projects`, `notes`, `focus`, `planning`, `data`) |
| `src-tauri/src/db/` | SQLite: connection, migrations, `Db::write` transactions (`mod.rs`); repositories `settings`, `websites`, `inbox`, `tasks`, `projects`, `notes`, `focus`, `planning`, `reminders`, `search`, `export` |
| `src-tauri/migrations/` | Numbered SQL migrations, embedded in the binary |
| `src-tauri/src/focus.rs` | Focus session state machine, clock-injected and unit tested |
| `src-tauri/src/timer.rs` | Focus deadline thread and "time's up" notification |
| `src-tauri/src/scheduler.rs` | Reminder and "due today" delivery thread |
| `src-tauri/src/blocking.rs` | Blocking on/off setting and the domains to block |
| `src-tauri/src/main.rs` | Binary entry point → `daemon::run()` with `--daemon`, else `chitta_lib::run()` |
| `src-tauri/src/daemon.rs` | Privileged daemon: socket server + Windows service glue |
| `src-tauri/src/ipc.rs` | App ↔ daemon message types and client |
| `src-tauri/src/install.rs` | One-time elevated daemon install per OS |
| `src-tauri/src/hosts.rs` | Hosts file block editing + DNS flush |
| `src-tauri/src/mobile.rs` | Android bridge to `ChittaPlugin` (focus notification, reminder alarms, widget, launch actions) |
| `src-tauri/gen/android/` | Android Gradle project: Kotlin plugin, receivers, tile, widget, manifest, signing (committed, edited by hand) |
| `frontend/src/lib/platform.ts`, `lib/device.ts` | `isMobile`; syncing the phone and acting on launch actions |
| `src-tauri/src/tray.rs` | Status bar / tray icon and menu; icon lit while a focus session runs |
| `scripts/generate-icons.sh` | Cuts the two logos out of `assets/logo/chitta.png` and renders app, tray (`src-tauri/icons/status/`), favicon and Android icons |
| `src-tauri/Cargo.toml` | Rust crate + Tauri dependencies |
| `src-tauri/tauri.conf.json` | Tauri config (window, bundle, build hooks) |
| `src-tauri/capabilities/default.json` | Permissions for the main window |
| `frontend/src/lib/api/` | Typed Tauri command bindings |
| `frontend/src/routes/+layout.svelte` | Sidebar navigation, keyboard chords, theme, status icon, website autosave |
| `frontend/src/routes/+page.svelte` | Home: today / inbox counts, blocking status |
| `frontend/src/routes/tasks/+page.svelte` | Inbox, Today / Upcoming / Backlog / Done / Archived, projects and areas, task detail panel |
| `frontend/src/routes/memory/+page.svelte` | Notes (Markdown editor + preview, links) and journal |
| `frontend/src/lib/components/shell/` | Quick Capture, search dialog, toasts |
| `frontend/src/lib/components/tasks/`, `memory/` | Task row and detail, inbox list; note editor, journal, link picker |
| `frontend/src/lib/components/focus/` | Focus setup, session, wrap-up, context form, resume card, distraction review, restart prompt; `workflows.svelte.spec.ts` covers PRD §14.1–14.3 |
| `frontend/src/lib/components/planning/` | Day planner, priorities, energy picker, reflection; `low-energy.svelte.spec.ts` covers PRD §14.4 |
| `frontend/src/lib/planning.ts`, `lib/plan.svelte.ts` | Plain-language planning helpers and the day plan store |
| `frontend/src/lib/focus.ts`, `lib/focus.svelte.ts` | Session timing (pure) and the app-wide focus store |
| `frontend/src/lib/testing/fake-api.ts` | In-memory fake of the focus/task commands for workflow tests |
| `frontend/src/lib/dates.ts` | Local dates and plain-language due labels |
| `frontend/src/routes/settings/` | General (theme, About) and `blocking/` (on/off, setup, modes, websites, unblock wait) |
| `frontend/src/lib/blocking.svelte.ts` | App-wide blocking store |
| `frontend/src/lib/navigation.ts` | Destinations and `g`-chord shortcuts |
| `frontend/src/lib/components/WebsitesTab.svelte` | Website list grouped by category (one row per site; `www.` is added when blocking) |
| `frontend/src/lib/domains.ts` | Domain normalization and bulk-paste parsing |
| `frontend/src/routes/+layout.ts` | SPA config (`ssr = false`, `prerender = true`) |
| `frontend/vite.config.ts` | Vite and SvelteKit config (`adapter-static` with SPA fallback) and the Vitest projects |
| `.mise.toml` | Toolchain versions |
| `Makefile` | Build automation |
| `packaging/arch/PKGBUILD` | Arch package, repackaged from the Tauri `.deb` (release workflow) |
| `packaging/msix/AppxManifest.xml` | MSIX manifest template (release workflow fills in version, arch and publisher) |
| `packaging/install-tree.sh` | Installs a source-built binary + `.desktop` + icons (Alpine, AUR source, Solus, FreeBSD) |
| `packaging/*/` | One directory per format; `{{PLACEHOLDER}}` values are filled in by the release workflow |
| `scripts/generate-manifests.sh` | Fills the package-manager templates with the release's checksums |
| `flake.nix`, `packaging/nix/` | Nix package and NixOS module (`services.chitta`) |
| `data/default-blocklist.json` | Larger categorized block list (not used; the seeded defaults are in `src-tauri/src/db/websites.rs`) |
| `docs/` | `PRD.md`, `ROADMAP.md`, `ARCHITECTURE.md`, `DATA_MODEL.md`, `ADR/`, `COLORS.md` |

---

## Outstanding TODOs

The plan for turning the blocker into the full Chitta product (tasks, focus sessions, resume cards, Android, sync) is in `docs/ROADMAP.md`.

- Test the daemon install on Linux and Windows
- Sign the MSIX (or publish via the Microsoft Store) and check the daemon install works from the packaged app
- Test the daemon install end to end on AppImage, Snap, Alpine (OpenRC), Void (runit), Slackware, FreeBSD and NixOS, and the macOS `.pkg`
- Slackware 15.0's glibc (2.33) is older than Ubuntu 22.04's (2.35), so the `.txz` only runs on Slackware -current
- Submit the package manifests (Homebrew tap, winget, Scoop bucket, Chocolatey, AUR, Snap Store, …)
- Comprehensive cross-platform testing
- Android: export (no folder picker), the "due today" note while the app isn't running, a CI job, and a test on a real phone

---

## Conventions

- Rust follows `cargo fmt` / `cargo clippy`
- Frontend uses Prettier + ESLint (see `frontend/eslint.config.js`)
- Path alias in frontend: `#lib/*` → `frontend/src/lib/*` (subpath imports in `package.json`; SvelteKit 3 removed `$lib`)
- Do not edit generated files under `frontend/.svelte-kit/`, `src-tauri/gen/schemas/` or `src-tauri/gen/android/**/generated/`; the rest of `src-tauri/gen/android/` is ours to edit
- Android builds need the frontend's Tauri CLI (`frontend/node_modules/.bin/tauri`), the one Gradle calls back into (`gen/android/buildSrc`); a different version fails the CLI handshake
