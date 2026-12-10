# 5. Tauri v2 for Android, not a separate Kotlin app

Date: 2026-12-09 · Status: accepted (resolves ROADMAP D2 and D3)

## Context

The PRD (§8.1) recommends Kotlin + Jetpack Compose + Room for the Android companion. It assumed
a Wails desktop app, which can't target Android. Chitta's desktop app is Tauri v2 + Rust
(ADR 0001), and Tauri v2 can build Android apps.

With a separate Kotlin app, every feature is written twice: the schema, the migrations, the focus
state machine, the planning rules and the reminder logic. JSON schema contracts would then be
needed to keep the two apps from drifting.

## Decision

Build the Android app with Tauri v2 from the same crate and the same Svelte frontend. Write Kotlin
only for what Android requires to be native, as a local Tauri plugin:

- the share-sheet target and the Quick Settings "Capture" tile, which open the app with a
  pending action
- the focus foreground service, with an ongoing notification
- exact alarms for the focus deadline and for reminders, re-armed after reboot
- the home-screen widget showing today's priorities

## Consequences

- One database layer: the same migrations, rusqlite and `Db` run on Android. Room and the
  `contracts/schemas` check (D3) aren't needed. Sync (Phase 5) compares like with like.
- The UI must work on a phone. Pages get a narrow layout with bottom navigation, and lists and
  details show one at a time instead of side by side.
- Desktop-only parts (the blocking daemon, the hosts file, the tray) are compiled only for desktop
  (`#[cfg(desktop)]`). On Android their commands report that blocking isn't available.
- Kotlin code lives in the plugin and in `src-tauri/gen/android`. Tauri generates the latter once,
  and it is then committed and edited like normal source.
- If the webview UI ever feels too far from native on Android, individual screens can still be
  rewritten in Compose behind the same Rust commands.
