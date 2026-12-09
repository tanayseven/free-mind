# Plan: blocking distracting apps on Android

Status: proposed · Fits after Phase 4 (Android companion), as the Android half of "blocking as
an adapter" (ROADMAP Phase 6).

## Goal

The Android version of desktop website blocking. When the user opens an app they marked as
distracting, while blocking is on, Chitta draws a calm full-screen panel over it. The panel says
what they meant to focus on and offers a way back. The blocked apps, when blocking applies, and the
unblock wait all come from Chitta's settings, the same way the website list does on desktop.

The PRD's rules carry over:

- Opt-in, and off by default (ADR 0004).
- An aid, not a jail. The user can always get through after a short wait.
- No shame. The panel never says "blocked", "failed" or "caught you".
- Local only. App usage is checked on the device and never stored or sent anywhere.

## How it works

```
Rust (settings, blocked app list, focus state)
  ↓ sync_device: pushes a small "block state" snapshot to Kotlin (as for the widget)
Kotlin AppGuardService (foreground service, only while blocking applies)
  ↓ every ~1 s while the screen is on: which app is in front? (UsageStatsManager)
  ↓ if it's on the list and not temporarily allowed
Overlay (WindowManager, TYPE_APPLICATION_OVERLAY) drawn over that app
```

### 1. Detecting the app in front

- Use **`UsageStatsManager.queryEvents`** and look for the latest `ACTIVITY_RESUMED` event in the
  last few seconds. It needs the special "Usage access" permission (`PACKAGE_USAGE_STATS`), which
  the user grants on a system settings screen. Chitta opens that screen with
  `Settings.ACTION_USAGE_ACCESS_SETTINGS`.
- Check every second, only while the screen is on and blocking applies. Stop on `SCREEN_OFF`;
  start again on `USER_PRESENT`.
- **Not an AccessibilityService.** It would react instantly, but Google Play only allows that API
  for accessibility tools. It also gives full read access to the screen, which is far more than
  Chitta needs, and it's a privacy cost we don't want.

### 2. Drawing over the app

- Needs "Display over other apps" (`SYSTEM_ALERT_WINDOW`), granted on the system screen opened by
  `Settings.ACTION_MANAGE_OVERLAY_PERMISSION`.
- A full-screen `TYPE_APPLICATION_OVERLAY` view that takes touches, so the app underneath can't be
  used. It uses Chitta's colours (`docs/COLORS.md`) and follows the system light or dark theme.
- What the panel shows:
  - "This is one of the apps you asked Chitta to hold back."
  - During a focus session: the task, its next action and the time left.
  - **Back to my task**, which opens Chitta on Focus, or **Go home**, which opens the launcher.
    Either one removes the overlay.
  - **Open anyway**. It starts the unblock wait (the existing `unblock_waiting` setting, 30 s by
    default) as a calm countdown. After it, that app is allowed for 5 minutes, and the overlay
    comes back after that if blocking still applies. Each "open anyway" can be noted in the session
    context, but only if the user turns that on; it is off by default.
- The overlay is removed when the user leaves the app, when blocking stops, or when the screen
  locks.

### 3. Foreground service

- `AppGuardService`, type `specialUse`, with a quiet ongoing notification: "Holding back N apps
  until 16:30". It runs only while blocking applies and stops itself afterwards.
- During a focus session it can share the focus service's notification, so the user sees one
  notification, not two.
- Android 14+ requires the `FOREGROUND_SERVICE_SPECIAL_USE` permission, and Play Console requires
  a written justification for it ("a timer and app-blocking service the user starts explicitly").

## Settings and data

| What | Where |
|------|-------|
| The blocked apps | New syncable table `blocked_apps`: `package_name`, `label`, `category`, `enabled`, `position` (like `blocked_websites`). Migration `0005_blocked_apps.sql` |
| On or off | Uses the existing `blocking_enabled` setting. On Android it means app blocking |
| When it applies | **Free** (on until the user stops it, behind the unblock wait), **During focus sessions** (the existing "block during this session" option), and later **Schedule** (as on desktop) |
| Unblock wait | The existing `unblock_waiting` setting, shared with desktop |
| Temporary allows | Kept only on the device (Kotlin `SharedPreferences`) and never synced: they are about one phone, one moment |

- **Picking apps.** Settings → "App blocking" lists the apps that have a launcher icon. Kotlin gets
  them through `PackageManager.queryIntentActivities(MAIN/LAUNCHER)`. A `<queries>` entry in the
  manifest is enough for that, so `QUERY_ALL_PACKAGES` isn't needed. Apps are grouped by
  `ApplicationInfo.category` (social, video, games, news, other). Chitta suggests a starter set
  from the user's installed apps that are in those categories, and the user ticks what to add.
- **Never blockable.** Chitta itself, the phone and emergency dialler, SMS, the launcher, System UI,
  Settings and the current keyboard. This list is hard-coded, so the phone can never become
  unusable.
- **Sync (Phase 5).** The app list syncs like the website list, but only apps installed on the
  phone can be blocked there. Desktop shows the website list; Android shows the app list.

## Rust ↔ Kotlin

- Rust commands: `list_installed_apps` (asks Kotlin), `load_blocked_apps` and
  `save_blocked_apps(apps)` (DB), `app_blocking_permissions` (usage access, overlay, notifications)
  and `open_permission_settings(which)`.
- `sync_device` sends this snapshot:
  `{ enabled, mode, blockedPackages, unblockWaitSeconds, focus: { task, nextAction, endsAt } | null }`.
  Kotlin stores it and starts or stops `AppGuardService` to match. Kotlin never opens the
  database.
- The decision is one pure Kotlin function, unit tested:
  `shouldBlock(package, snapshot, allows, now)`.

## Steps

1. Migration, repository and commands for `blocked_apps`, with Rust tests (like `websites.rs`).
2. Kotlin: list installed apps; the permission checks and the screens that open the system
   settings.
3. Kotlin: `AppGuardService` with usage polling, the screen on/off handling and `shouldBlock`
   (JUnit tests).
4. Kotlin: the overlay view, with Back to my task, Go home and Open anyway (countdown, then a
   temporary allow).
5. Frontend: Settings → App blocking on Android. Setup explains each permission in one sentence
   before opening the system screen, then shows the app picker and the Free mode switch. The Focus
   setup checkbox becomes "Block distracting apps until the session ends".
6. `sync_device` sends the block state; the guard service starts and stops with it.
7. Manual checklist on an emulator and a real phone:
   - The overlay appears within about 1 s.
   - Back to my task, Go home and Open anyway all work.
   - The overlay goes away when blocking ends.
   - Behaviour after a reboot.
   - Behaviour after revoking each permission.
   - Battery use over an hour.
8. Docs: ADR 0006 (usage stats + overlay, not accessibility), DATA_MODEL, CLAUDE.md, and the Play
   Store declarations for special-use FGS, usage access and overlay.

## Risks and limits

| Risk | Mitigation |
|------|------------|
| ~1 s delay: the app shows briefly before the overlay | Acceptable for an aid. Poll every 500 ms during focus sessions |
| Battery drain from polling | Poll only while the screen is on and blocking applies. Check that cost stays under ~1% an hour |
| OEM battery savers (Xiaomi, Samsung, …) kill the service | Ask once to be excluded from battery optimisation, and link to dontkillmyapp.com |
| The user revokes a permission | Settings shows that blocking is paused and why, with one button to fix it. No nagging notifications |
| Play Store review of special permissions | Write clear in-app explanations and the declarations up front. Without approval, ship app blocking only in the F-Droid / direct-APK build |
| Users who find any friction distressing | It's opt-in. "Open anyway" is always there. The wait is configurable down to 0 |
