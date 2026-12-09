# 1. Tauri and Rust for the desktop app, not Wails and Go

Date: 2026-12-09 · Status: accepted

## Context

The PRD (§8.1) recommends Wails + Go for the desktop app. This codebase started on Wails and was
moved to Tauri v2 + Rust before the PRD was written. It already ships a privileged helper, a tray
and installers for every major platform on Tauri.

## Decision

Keep Tauri v2 + Rust. Read "Go" in the PRD as "Rust" for desktop application logic.

## Consequences

- Everything the PRD asks of the desktop shell exists as an official Tauri plugin: global
  shortcut, notifications, autostart, dialogs, single instance.
- Tauri v2 can also build for Android, which Wails can't. Whether to use it for the companion app
  is decided separately (ROADMAP.md, D2).
- A sync service, if written in Rust, can share types and conflict logic with the desktop app.
