<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Chitta logo" width="160" height="160">
</p>

<h1 align="center">Chitta</h1>

<p align="center">Block distracting websites and stay focused.</p>

<p align="center">

[![Tauri](https://img.shields.io/badge/Tauri-2-24C8D8?style=flat&logo=tauri&logoColor=white)](https://tauri.app)
[![Rust](https://img.shields.io/badge/Rust-stable-000000?style=flat&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Svelte](https://img.shields.io/badge/Svelte-5-FF3E00?style=flat&logo=svelte&logoColor=white)](https://svelte.dev)
[![SvelteKit](https://img.shields.io/badge/SvelteKit-2-FF3E00?style=flat&logo=svelte&logoColor=white)](https://svelte.dev/docs/kit)
[![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?style=flat&logo=typescript&logoColor=white)](https://www.typescriptlang.org/)
[![Tailwind CSS](https://img.shields.io/badge/Tailwind%20CSS-4-06B6D4?style=flat&logo=tailwindcss&logoColor=white)](https://tailwindcss.com)
[![Vite](https://img.shields.io/badge/Vite-7-646CFF?style=flat&logo=vite&logoColor=white)](https://vite.dev)
[![Node.js](https://img.shields.io/badge/Node.js-25.6.1-5FA04E?style=flat&logo=nodedotjs&logoColor=white)](https://nodejs.org)
[![mise](https://img.shields.io/badge/mise-managed-1E1E2E?style=flat)](https://mise.jdx.dev)

[![CI](https://github.com/tanayseven/free-mind/actions/workflows/ci.yml/badge.svg)](https://github.com/tanayseven/free-mind/actions/workflows/ci.yml)
[![Release](https://github.com/tanayseven/free-mind/actions/workflows/release.yml/badge.svg)](https://github.com/tanayseven/free-mind/actions/workflows/release.yml)
[![Latest release](https://img.shields.io/github/v/release/tanayseven/free-mind?include_prereleases&style=flat&logo=github&label=latest%20release&color=FFD700)](https://github.com/tanayseven/free-mind/releases/latest)
[![Last commit](https://img.shields.io/github/last-commit/tanayseven/free-mind?style=flat)](https://github.com/tanayseven/free-mind/commits/main)
[![Offline only](https://img.shields.io/badge/offline-only-2E7D32?style=flat)](#about)
[![Zero data collection](https://img.shields.io/badge/data%20collection-none-2E7D32?style=flat)](#about)

[![macOS](https://img.shields.io/badge/macOS-000000?style=flat&logo=apple&logoColor=white)](https://github.com/tanayseven/free-mind/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-0078D4?style=flat)](https://github.com/tanayseven/free-mind/releases/latest)
[![Linux](https://img.shields.io/badge/Linux-FCC624?style=flat&logo=linux&logoColor=black)](https://github.com/tanayseven/free-mind/releases/latest)
[![FreeBSD](https://img.shields.io/badge/FreeBSD-AB2B28?style=flat&logo=freebsd&logoColor=white)](https://github.com/tanayseven/free-mind/releases/latest)
[![NixOS](https://img.shields.io/badge/NixOS-flake-5277C3?style=flat&logo=nixos&logoColor=white)](flake.nix)

</p>

## About

Chitta is a desktop application designed to help users maintain focus by blocking distracting websites and managing productive time intervals. It empowers users to concentrate on what matters most by eliminating digital distractions.

> **Status:** The app is being rebuilt on **Tauri v2 + Rust**. The current codebase is a scaffold with a working UI and stubbed backend commands — website blocking is not implemented yet.

## Features & Scope

### Platform Support
- **Cross-Platform Desktop Application**: Available for Windows, macOS, and Linux
- **Architecture Support**: Compatible with both x86_64 and ARM64 processors

### Core Functionality
- **Website Blocking**: Prevents access to user-defined distracting websites *(planned)*
- **Time Management**: Tracks and manages focus sessions with various timer options
- **Customizable Blocking**: Manage individual websites or entire categories
- **Permission Requirements**: Will require administrator/root privileges for website blocking

### Privacy & Security
- **100% Privacy-Focused**: Operates entirely locally without sending any data over the network
- **No Data Collection**: Your browsing habits and focus patterns remain on your device
- **No Internet Dependency**: Functions fully offline after installation

## Architecture

Chitta is a single Tauri process:

```
Frontend (SvelteKit / TypeScript / Tailwind)
    ↓ Tauri `invoke` (frontend/src/lib/api.ts)
src-tauri (Rust) — #[tauri::command] handlers
```

- **Frontend** — SvelteKit built as a static SPA and served in the native webview.
- **Rust backend** (`src-tauri/`) — exposes commands via `#[tauri::command]`, currently stubbed.

### Focus Timer (planned)

| Timer Type | Description                                                               |
|------------|---------------------------------------------------------------------------|
| Pomodoro   | Alternates between focus sessions and breaks                              |
| Countdown  | Counts down from a user-defined focus period, then switches to break time |
| Stopwatch  | Tracks elapsed time since focus mode was activated                        |
| Schedule   | Automatically manages focus/break periods based on pre-defined schedules  |

### Technical Stack

- **Backend**: Rust + [Tauri v2](https://v2.tauri.app)
- **Frontend**: TypeScript + SvelteKit + Tailwind CSS
- **Toolchain**: [mise](https://mise.jdx.dev) (Rust, Node, Tauri CLI)

## Development Setup

### Prerequisites

Install [mise](https://mise.jdx.dev/getting-started.html). It manages the Rust,
Node, and Tauri CLI versions pinned in `.mise.toml`.

On **Linux** you also need the Tauri system dependencies (`webkit2gtk`, etc.) —
see the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). macOS
and Windows use the system webview and need no extra packages.

### Setup

```shell
mise install                 # Rust, Node, Tauri CLI
npm ci --prefix frontend     # frontend dependencies
```

### Running the Application

```shell
make dev      # development mode (tauri dev)
make build    # build the desktop bundle (tauri build)
```

See `make help` for all targets, or the `run` skill under `.claude/skills/run`.

## License

(Decision pending)
