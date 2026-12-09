# 4. Distraction blocking is optional

Date: 2026-12-09 · Status: accepted

## Context

Website blocking is what the app did before it became Chitta. The PRD (§5.9) makes blocking an
opt-in, post-MVP subsystem behind platform adapters, and says the product must not imply that
blocking replaces attention management.

## Decision

- Blocking moves out of Home into Settings → Distraction blocking, behind an on/off switch.
- New installs start with it off. Where the helper is already installed (someone who used the
  blocker before), it starts on.
- The helper is only connected to, or installed, when blocking is on. The admin prompt appears
  when the user turns blocking on, never at app start.
- Blocking can't be turned off while a block is active, so the unblock countdown still applies.

## Consequences

- Chitta's core features never need admin rights.
- The tray's Start Blocking opens the blocking settings when blocking is off.
- Later (Phase 6) the hosts-file helper becomes the first implementation of a `BlockingAdapter`,
  and a focus session can optionally block during the session.
