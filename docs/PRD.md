# CHITTA — Product Requirements Document and Implementation Plan

_Converted from Chitta_Product_Requirements_and_Implementation_Plan.pdf (v1.0, December 2026). The implementation plan that adapts it to this codebase is in [ROADMAP.md](ROADMAP.md)._

An ADHD operating system for focus, planning, memory and task management.

|                  |                                                          |
| ---------------- | -------------------------------------------------------- |
| Version          | 1.0 — Proposed                                           |
| Date             | December 2026                                            |
| Platforms        | Desktop + Android companion                              |
| Initial scope    | Personal tool, designed for possible open-source release |
| Product approach | Local-first, offline-capable, privacy-conscious          |

> **PRODUCT PROMISE**
>
> Spend less mental energy managing yourself, and more energy doing what matters.

This document defines the product vision, users, requirements, MVP boundaries, architecture, data model, delivery plan, acceptance criteria and key risks for Chitta.

## Contents

- [1. Executive summary](#1-executive-summary)
- [2. Product vision and principles](#2-product-vision-and-principles)
- [3. Users and use cases](#3-users-and-use-cases)
- [4. Goals, non-goals and success measures](#4-goals-non-goals-and-success-measures)
- [5. Product modules and functional requirements](#5-product-modules-and-functional-requirements)
- [6. Cross-platform requirements](#6-cross-platform-requirements)
- [7. UX and interaction model](#7-ux-and-interaction-model)
- [8. Technical architecture](#8-technical-architecture)
- [9. Data model and persistence](#9-data-model-and-persistence)
- [10. Synchronisation strategy](#10-synchronisation-strategy)
- [11. Privacy, security and reliability](#11-privacy-security-and-reliability)
- [12. MVP scope and release criteria](#12-mvp-scope-and-release-criteria)
- [13. Implementation roadmap](#13-implementation-roadmap)
- [14. Testing and acceptance scenarios](#14-testing-and-acceptance-scenarios)
- [15. Risks and mitigations](#15-risks-and-mitigations)
- [16. Open decisions and next steps](#16-open-decisions-and-next-steps)
- [Appendix A. Initial repository structure](#appendix-a-initial-repository-structure)
- Appendix B. Example schemas

Document status: Proposed. Requirements should be validated through daily personal use before being treated as a stable public product specification.

## 1. Executive summary

Chitta is a personal operating system designed to help people with ADHD manage attention, executive functioning, tasks, time and working memory. It combines a lightweight task manager, focus companion, external memory, daily planner and context-resumption system.

The product is intended to reduce the cognitive effort required to organise and execute work. It should not demand elaborate planning or perfect consistency from its users. Essential workflows must remain usable offline, and users must retain ownership of their data.

The initial product targets a single primary user across desktop and Android. The desktop application is the main environment for deep work; Android is a companion for quick capture, reminders, lightweight planning and continuity.

> **Core loop**
>
> Capture → Understand → Plan → Focus → Remember → Resume → Reflect

The defining capability is context preservation. Chitta should remember what the user was doing, what they learned, what remains unresolved and the next concrete action. A timer or blocker alone is not sufficient differentiation.

## 2. Product vision and principles

Vision: make it easier for people with ADHD to start, continue and resume meaningful work by externalising memory and reducing avoidable decisions.

### 2.1 Product principles

- **Externalise memory:** capture commitments, ideas and working context outside the user's head.
- **Make starting easy:** expose a small, concrete next action rather than a large ambiguous project.
- **Progress over perfection:** unfinished work is carried forward without shame or punitive streaks.
- **Preserve context:** interruptions should not force users to reconstruct their thinking.
- **Flexible structure:** plans and focus durations are suggestions that users can change.
- **Low cognitive overhead:** capturing and maintaining Chitta should take very little effort.
- **Privacy and portability:** local data remains accessible, exportable and usable without a cloud account.

### 2.2 Product boundaries

> Chitta is an organisational and productivity tool, not a medical device, diagnostic product, medication manager or substitute for professional ADHD care.

## 3. Users and use cases

### 3.1 Primary user

Adults with ADHD who work in knowledge-intensive roles and may experience task initiation difficulty, context switching, time blindness, working-memory limitations, prioritisation difficulty and inconsistent routines. The initial design should be validated against a software-engineering workflow with multiple projects, code reviews, debugging and learning activities.

### 3.2 Core user jobs

| User job                                 | Chitta should help by                                                   |
| ---------------------------------------- | ----------------------------------------------------------------------- |
| Capture something before it is forgotten | Providing a low-friction inbox available from desktop and Android.      |
| Decide what to work on                   | Showing a small set of priorities and a concrete suggested next action. |
| Start a difficult task                   | Breaking ambiguous work into an approachable first step.                |
| Stay with one task                       | Providing a focused workspace and optional distraction controls.        |
| Handle an interruption                   | Saving progress, decisions, blockers and the next action.               |
| Resume after a gap                       | Presenting a concise, trustworthy resume card.                          |
| Find past information                    | Searching notes, tasks, projects and session history.                   |

### 3.3 Example software-engineering scenarios

- A developer is debugging a production issue, is interrupted by a meeting, and needs to resume without repeating experiments.
- A developer has an interesting technical thought during implementation and wants to capture it without opening a browser rabbit hole.
- A developer returns to a feature after several days and needs to recall the architecture decision, last progress and next step.
- A developer has low energy and needs help selecting a small, useful action rather than abandoning the day.

## 4. Goals, non-goals and success measures

### 4.1 Product goals

1. Reduce the friction between choosing a task and beginning it.
2. Reduce time and effort required to resume interrupted work.
3. Make capture reliable and fast across devices.
4. Provide a coherent task, project and personal-memory system.
5. Support offline use and protect user ownership of data.
6. Encourage sustainable work patterns without guilt-driven mechanics.

### 4.2 Non-goals for the MVP

- AI autonomous agents or automatic task execution.
- Social networking, team collaboration or shared workspaces.
- Medical diagnosis, symptom scoring or treatment recommendations.
- Medication tracking.
- Complex habit tracking, streaks or competitive leaderboards.
- Full calendar optimisation and automatic scheduling.
- Automatic surveillance of user activity or productivity.
- Cloud-dependent operation.

### 4.3 Success measures

| Metric                  | Definition / signal                                                               |
| ----------------------- | --------------------------------------------------------------------------------- |
| Task initiation latency | Elapsed time from selecting a task to starting a focus session.                   |
| Context recovery time   | Time required to understand the last state and resume work.                       |
| Capture reliability     | Captured items successfully persisted and later retrievable.                      |
| Focus engagement        | Sessions started, paused, resumed and completed; not a measure of personal worth. |
| Planning overhead       | Time spent preparing the day or maintaining the system.                           |
| Weekly usefulness       | Whether the user reports lower cognitive friction and fewer lost threads.         |

> Success should be judged by reduced friction and improved continuity, not by maximising hours in the application or raw task counts.

## 5. Product modules and functional requirements

### 5.1 Quick capture and inbox

Purpose: capture tasks, ideas, notes, questions and reminders with minimal interruption. All captures initially enter a single inbox; categorisation can happen later.

- FR-01.1 — Create a capture from desktop global shortcut and Android entry points.
- FR-01.2 — Support capture types: task, note, idea, question and reminder.
- FR-01.3 — Permit title/body-only capture; all other fields are optional.
- FR-01.4 — Persist locally before attempting any network operation.
- FR-01.5 — Process inbox items into tasks, notes, projects or archive.
- FR-01.6 — Preserve creation time and source device.

> Acceptance: a basic text capture should require no more than two interactions after opening the capture interface. Captures must work offline and appear in the inbox after app restart.

### 5.2 Task and project management

- FR-02.1 — Create, edit, complete, defer, archive and search tasks.
- FR-02.2 — Support projects and ongoing areas of responsibility.
- FR-02.3 — Support status, priority, due date, estimated duration and optional energy/interest attributes.
- FR-02.4 — Support a plain-language next-action field.
- FR-02.5 — Allow tasks to be created without project, due date or priority.
- FR-02.6 — Preserve completed tasks and their history.
- FR-02.7 — Provide Today, Upcoming, Inbox and Backlog views.
- FR-02.8 — Carry unfinished priorities forward without marking them as failures.

> Acceptance: a task can be captured quickly, later organised, given a next action and retrieved after completion or archival.

### 5.3 Daily planning and prioritisation

- FR-03.1 — Select a small number of daily priorities.
- FR-03.2 — Suggest tasks using due date, priority, project relevance and optional energy/interest information.
- FR-03.3 — Allow manual ordering and replacement of suggestions.
- FR-03.4 — Provide a short daily planning note and end-of-day reflection.
- FR-03.5 — Avoid filling every available time slot or enforcing a rigid timetable.
- FR-03.6 — Support low-energy planning with smaller actions and a reduced interface.

> Acceptance: a user can make a useful daily plan in a few minutes, and can change it at any time.

### 5.4 Focus sessions

- FR-04.1 — Start a focus session associated with one task, or start an unassigned session.
- FR-04.2 — Support configurable duration, pause, resume, stop and completion.
- FR-04.3 — Support short sessions as well as longer deep-work sessions.
- FR-04.4 — Persist session state so app restart does not lose the session.
- FR-04.5 — Use elapsed-time calculations based on timestamps/monotonic clocks rather than decrement-only timers.
- FR-04.6 — Record planned and actual duration, status and timestamps.
- FR-04.7 — Offer optional break reminders and session completion prompts.

> Acceptance: session state survives application restart; a session can end without completing the task; a paused or interrupted session can be resumed or closed with context.

### 5.5 Distraction catcher

- FR-05.1 — Provide a one-action capture surface during focus.
- FR-05.2 — Save distraction text to the inbox or a session-linked distraction list.
- FR-05.3 — Return the user to the active session immediately after capture.
- FR-05.4 — Allow distractions to be reviewed after the session.
- FR-05.5 — Do not automatically open captured links or launch research.

> Acceptance: a distraction can be captured without ending the active focus session or losing its elapsed-time state.

### 5.6 Context journal and resume cards

- FR-06.1 — Record objective, progress, decisions, blockers, open questions and next action.
- FR-06.2 — Allow a context record to be attached to a task and focus session.
- FR-06.3 — Preserve each session's context as history rather than overwriting prior records.
- FR-06.4 — Show the latest relevant context when opening or resuming a task.
- FR-06.5 — Provide a concise resume card with last progress, next action and unresolved questions.
- FR-06.6 — Allow manual edits and corrections to generated or suggested summaries.

> Acceptance: after closing and reopening the application, the user can retrieve the last known task state and continue without reconstructing the entire investigation.

### 5.7 Notes, journal and knowledge retrieval

- FR-07.1 — Create and edit Markdown-compatible notes.
- FR-07.2 — Create daily journal entries.
- FR-07.3 — Link notes to tasks and projects.
- FR-07.4 — Search tasks, notes, projects, daily logs and session history offline.
- FR-07.5 — Support full-text indexing using SQLite FTS5 or an equivalent local index.
- FR-07.6 — Export notes in Markdown and structured records in JSON.

### 5.8 Notifications and reminders

- FR-08.1 — Notify on focus completion and optional break boundaries.
- FR-08.2 — Support user-defined reminders and due-date notifications.
- FR-08.3 — Allow notification categories to be disabled independently.
- FR-08.4 — Avoid repeated or guilt-inducing reminders.
- FR-08.5 — Make reminder delivery resilient to app backgrounding and device restart where platform APIs permit.

### 5.9 Optional distraction blocking

Website and application blocking is a post-core-MVP subsystem. It must be opt-in, transparent and easy to override. Platform-specific implementations should be isolated behind adapters. The product must not imply that blocking is a substitute for attention management or clinical care.

## 6. Cross-platform requirements

### 6.1 Desktop application

- System tray presence and quick access.
- Global keyboard shortcut for quick capture.
- Keyboard-first navigation and accessible focus states.
- Native notifications.
- Focus timer that remains accurate when the window is hidden.
- Optional launch at startup.
- Optional website/application blocking through platform-specific adapters.
- Local database, backup and export controls.

### 6.2 Android companion

- Quick capture from app, share sheet and notification actions where supported.
- Task and project review.
- Daily plan and lightweight journal entry.
- Focus session start, pause, resume and stop controls.
- Local notifications and reminder scheduling.
- Home-screen widget and Quick Settings tile where supported and appropriate.
- Offline-first local persistence.
- Respect Android background execution and battery optimisation restrictions.

### 6.3 Cross-device experience

> Both clients should share the same conceptual data model and stable identifiers. Essential workflows must work locally. Synchronisation should be eventual, observable and recoverable; a network outage must not block capture or focus work.

## 7. UX and interaction model

### 7.1 Primary navigation

| Destination | Purpose                                                                             |
| ----------- | ----------------------------------------------------------------------------------- |
| Home        | Today's priorities, suggested next action, active projects and resume entry points. |
| Focus       | Single-task workspace, timer, distraction capture and session controls.             |
| Tasks       | Inbox, backlog, projects, areas and task details.                                   |
| Memory      | Notes, daily journals, session context and search.                                  |
| Insights    | Focus history, weekly review and descriptive trends.                                |

> Quick Capture should be globally accessible and should not be buried inside navigation.

### 7.2 Interaction principles

- Keep the focus screen visually quiet and show one active task.
- Use progressive disclosure: optional metadata should not block capture.
- Make the next action prominent on task and resume screens.
- Provide forgiving undo and defer actions.
- Use plain language rather than productivity jargon.
- Offer dark and light themes, readable typography and reduced motion.
- Do not use streaks, red failure states or shame-based copy.

### 7.3 Low-energy mode

A user may optionally indicate low, medium or high available energy. Chitta can then simplify the choice set and suggest a small next action. This is a user-controlled planning aid, not a clinical assessment or inference about the user's health.

## 8. Technical architecture

### 8.1 Recommended stack

| Layer                     | Recommendation                           | Notes                                                       |
| ------------------------- | ---------------------------------------- | ----------------------------------------------------------- |
| Desktop UI                | Wails + Svelte 5 + TypeScript            | Desktop shell and native integrations.                      |
| Desktop styling           | Tailwind CSS + shadcn-svelte             | Reusable accessible UI components.                          |
| Android UI                | Kotlin + Jetpack Compose                 | Native Android experience.                                  |
| Desktop application logic | Go                                       | Wails backend and platform adapters.                        |
| Android persistence       | SQLite via Room or compatible repository | Keep schema and semantics aligned with desktop.             |
| Desktop persistence       | SQLite                                   | Transactional local storage.                                |
| Search                    | SQLite FTS5                              | Offline full-text search.                                   |
| Contracts                 | OpenAPI + JSON schemas                   | Versioned sync and data contracts.                          |
| Sync service              | Go                                       | Optional self-hostable service; not required for local MVP. |

> Wails is a desktop framework, not an Android framework. Do not force the desktop UI into Android. For the MVP, implement native platform interfaces while keeping domain concepts and API/data contracts consistent. Shared Go logic can be evaluated later if it materially reduces duplication.

### 8.2 Logical architecture

Each client has a presentation layer, application services, platform adapters and local persistence. A sync service exchanges versioned changes between devices. The clients must remain fully useful when the sync service is unavailable.

### 8.3 Suggested components

- **Capture service:** accepts text and metadata from any capture surface.
- **Task service:** task, project, area and daily-plan operations.
- **Focus engine:** session lifecycle and elapsed-time calculations.
- **Context service:** append-only session context and resume-card retrieval.
- **Search service:** local indexing and retrieval.
- **Notification adapter:** platform-specific reminders.
- **Sync engine:** change queue, version checks, retry and conflict surfacing.
- **Backup/export service:** portable Markdown/JSON exports and database backups.

## 9. Data model and persistence

### 9.1 Core entities

| Entity         | Responsibility                                                        |
| -------------- | --------------------------------------------------------------------- |
| Task           | Actionable unit of work with status, priority and next action.        |
| Project        | Collection of related tasks and project context.                      |
| Area           | Ongoing responsibility that may contain projects.                     |
| InboxItem      | Unprocessed capture from any device.                                  |
| Note           | General knowledge, idea or reference.                                 |
| FocusSession   | A period of focused work, including lifecycle and duration.           |
| SessionContext | Progress, decisions, blockers and next action captured for a session. |
| DailyPlan      | Priorities and planning notes for a local calendar day.               |
| JournalEntry   | Daily activity and reflection.                                        |
| Distraction    | Thought captured during a focus session.                              |
| Reminder       | User-defined scheduled notification.                                  |

### 9.2 Data modelling rules

- Use stable UUID/ULID-style identifiers across devices.
- Persist timestamps in UTC; display them in the device's local timezone.
- Use explicit schema migrations.
- Prefer append-only session history for context and auditability.
- Represent deletion and archival in a sync-safe way, such as tombstones.
- Keep user-authored notes portable and exportable.
- Store enough metadata to identify the source device and last update.

### 9.3 Example task schema

```sql
CREATE TABLE tasks (
  id TEXT PRIMARY KEY,
  title TEXT NOT NULL,
  description TEXT,
  status TEXT NOT NULL DEFAULT 'todo',
  priority TEXT DEFAULT 'medium',
  project_id TEXT,
  next_action TEXT,
  estimated_minutes INTEGER,
  energy_level TEXT,
  interest_level INTEGER,
  due_at TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  completed_at TEXT
);
```

### 9.4 Example focus-session schema

```sql
CREATE TABLE focus_sessions (
  id TEXT PRIMARY KEY,
  task_id TEXT,
  started_at TEXT NOT NULL,
  ended_at TEXT,
  planned_duration INTEGER,
  actual_duration INTEGER,
  status TEXT NOT NULL,
  notes TEXT,
  next_action TEXT
);
```

The production schema should add indexes, foreign keys, source-device metadata, sync versions and migration tests. The examples above are illustrative starting points, not a complete final migration.

## 10. Synchronisation strategy

### 10.1 Principles

- Local writes succeed without network access.
- Synchronisation is asynchronous and retryable.
- Each record has a stable identifier and version metadata.
- Changes are exchanged through versioned contracts.
- Conflicts must not silently overwrite user data.
- Users can export their data without using sync.

### 10.2 Recommended MVP sequence

1. Build and validate the local database independently on each client.
2. Define shared JSON schemas and OpenAPI contracts.
3. Add a sync change log with entity ID, operation, version and timestamp.
4. Implement authenticated device registration and transport security.
5. Implement pull/push cursors and retryable offline queues.
6. Detect concurrent edits and surface conflicts for user resolution where automatic merging is unsafe.

### 10.3 Conflict handling

Do not assume last-write-wins is safe for all content. Simple scalar fields may use a documented version policy; rich notes and context entries should be preserved as separate revisions or append-only records. Deletions should be represented in a way that can propagate to offline devices.

> For a personal MVP, synchronisation can initially be deferred while local workflows are validated. Do not build a complex sync system before the data model and usage patterns are stable.

## 11. Privacy, security and reliability

### 11.1 Privacy requirements

- No mandatory account for local-only use.
- No advertising or sale of personal data.
- No external AI processing without explicit user consent.
- Clear controls for export, backup and deletion.
- Minimal collection of telemetry; analytics should be opt-in if introduced.
- Do not collect application activity or browsing history by default.

### 11.2 Security requirements

- Use OS-provided secure storage for credentials and encryption keys.
- Use TLS for all network synchronisation.
- Do not store plaintext sync credentials in the database.
- Validate imported data and sync payloads.
- Use database transactions for multi-step updates.
- Provide a documented backup and restore procedure.

### 11.3 Reliability requirements

- No silent data loss.
- Recover focus state after application restart.
- Database migrations must be tested against representative prior versions.
- Backups should be restorable, not merely created.
- Sync failure must not block local work.
- Search index can be rebuilt from source records.

## 12. MVP scope and release criteria

### 12.1 MVP features

| Feature                 | MVP?        | Release expectation                         |
| ----------------------- | ----------- | ------------------------------------------- |
| Quick capture and inbox | Yes         | Desktop and Android; offline persistence.   |
| Tasks and projects      | Yes         | Create, edit, complete, defer and search.   |
| Daily planning          | Yes         | Small priority list and carry-forward.      |
| Focus timer             | Yes         | Reliable lifecycle and restart recovery.    |
| Distraction capture     | Yes         | Capture without ending session.             |
| Session context         | Yes         | Progress, decisions, blockers, next action. |
| Resume cards            | Yes         | Retrieve latest context and resume.         |
| Daily journal           | Yes         | Simple entry and session links.             |
| Local search            | Yes         | Search across primary content.              |
| Desktop/Android sync    | Yes, staged | Basic reliable sync before public release.  |
| Website/app blocking    | No          | Post-MVP.                                   |
| AI assistant            | No          | Post-MVP and opt-in.                        |
| Advanced analytics      | No          | Post-MVP.                                   |

### 12.2 MVP release gate

- User can capture a task offline on either platform.
- User can plan and start a focus session around a task.
- Focus session survives app restart and device backgrounding within platform constraints.
- User can capture a distraction and return to focus.
- User can save progress, decisions, blockers and next action.
- User can retrieve a resume card after a gap.
- Search and export work without a network connection.
- Cross-device sync does not silently lose or overwrite user changes.
- Backup and restore have been tested.
- Core workflows are usable with keyboard and touch.

## 13. Implementation roadmap

Indicative schedule for a solo developer. Actual duration depends on platform integration, testing depth and the amount of UI polish. The order is more important than the calendar estimate.

| Phase                 | Indicative timing | Scope                                                                             | Deliverable                              |
| --------------------- | ----------------- | --------------------------------------------------------------------------------- | ---------------------------------------- |
| 0. Foundation         | Week 1            | Repository, app shells, design system, schemas, SQLite, navigation.               | Both apps launch; basic local workspace. |
| 1. External brain     | Weeks 2–3         | Capture, inbox, tasks, projects, notes, daily journal, search.                    | Offline task and memory system.          |
| 2. Focus engine       | Weeks 4–5         | Timer, session lifecycle, distraction capture, context history, resume cards.     | End-to-end desktop focus workflow.       |
| 3. Android companion  | Weeks 6–7         | Native task UI, quick capture, daily plan, focus controls, notifications, widget. | Useful mobile companion.                 |
| 4. Synchronisation    | Weeks 8–9         | Device registration, change log, push/pull, retries, conflict handling.           | Consistent desktop/mobile data.          |
| 5. Focus enhancements | Weeks 10–12       | Tray, global shortcut, blocking adapters, dashboard, weekly review.               | First complete personal release.         |

### 13.1 Phase 0 — Foundation

- Set up repository and CI for desktop and Android.
- Create design tokens and navigation shell.
- Define core entity schemas and migration conventions.
- Implement local database access and repository interfaces.
- Document architecture decisions and platform boundaries.

### 13.2 Phase 1 — External brain

- Implement inbox capture and processing.
- Implement task/project CRUD and next-action field.
- Implement notes and daily journal.
- Add local full-text search and export.
- Validate the workflow in daily personal use.

### 13.3 Phase 2 — Focus engine

- Implement focus session state machine.
- Persist and restore session state.
- Add distraction capture.
- Add session context records and resume cards.
- Test interruption and restart scenarios.

### 13.4 Phase 3 — Android companion

- Build native Android task and capture flows.
- Add notifications and share-sheet integration.
- Add focus controls and widget if feasible.
- Validate background behaviour and battery restrictions.

### 13.5 Phase 4 — Synchronisation

- Implement versioned sync contracts and device identity.
- Add change queue, cursor-based pull/push and retry.
- Add conflict detection and safe resolution.
- Test offline edits and reconnection.

### 13.6 Phase 5 — Enhancements

- Add desktop tray and global capture shortcut.
- Evaluate website and application blocking by platform.
- Add descriptive weekly insights.
- Prepare backup, restore, packaging and release documentation.

## 14. Testing and acceptance scenarios

Testing should focus on real workflows and failure conditions, not only CRUD coverage.

### 14.1 Task initiation

1. Open Chitta.
2. Select a task with a defined next action.
3. Start a focus session.
4. Confirm the focus screen presents only the relevant task context.

> Expected result: the user can begin without navigating through unnecessary screens or constructing a schedule.

### 14.2 Unexpected interruption

1. Work on a task and record progress.
2. Pause or stop because of an interruption.
3. Save decisions, blockers and next action.
4. Return later and open the resume card.

> Expected result: the user can resume without repeating the investigation or relying on memory.

### 14.3 Distraction capture

1. Start a focus session.
2. Capture an unrelated thought.
3. Return to the active session.
4. Review the captured item after the session.

> Expected result: the session remains intact and the thought is safely stored.

### 14.4 Low-energy day

1. Select low available energy, if the user chooses to do so.
2. Show a reduced choice set or small next actions.
3. Allow a short session.
4. Do not penalise an incomplete plan.

> Expected result: the application supports a small step without judgement or pressure.

### 14.5 Cross-device continuity

1. Create or edit a task on desktop while offline.
2. Make a change on Android.
3. Reconnect both devices.
4. Run sync and inspect conflicts.

> Expected result: changes are reconciled safely, and conflicts are visible rather than silently discarded.

### 14.6 Reliability tests

- Kill and restart the desktop app during a focus session.
- Background and resume the Android app during a session.
- Restart either device with pending unsynced changes.
- Restore a backup into a clean installation.
- Rebuild the search index and compare results.

## 15. Risks and mitigations

| Risk                       | Impact                                                          | Mitigation                                                                  |
| -------------------------- | --------------------------------------------------------------- | --------------------------------------------------------------------------- |
| Scope creep                | Core workflow remains unfinished.                               | Protect the MVP boundary; defer AI, blocking and advanced analytics.        |
| Sync complexity            | Data inconsistency or loss.                                     | Validate local workflows first; version contracts; test conflict scenarios. |
| Android background limits  | Timer or reminders behave inconsistently.                       | Use platform-supported scheduling and persist timestamps/state.             |
| Platform-specific blocking | High maintenance and permission complexity.                     | Use isolated adapters; treat blocking as optional post-MVP.                 |
| Overengineering            | Time spent building infrastructure instead of validating value. | Ship a vertical slice early and use it daily.                               |
| Excessive notifications    | App becomes another source of distraction.                      | Default to minimal notifications and user-controlled categories.            |
| Privacy concerns           | Loss of trust in a sensitive personal tool.                     | Local-first, opt-in external processing and transparent exports.            |
| Abandoned system           | Maintenance burden exceeds benefit.                             | Keep daily maintenance short; allow missed days without penalties.          |

## 16. Open decisions and next steps

The following decisions should be resolved through a short technical spike or personal-use validation, rather than delaying the first vertical slice.

| Decision                | Recommended default                                                                | When to resolve                  |
| ----------------------- | ---------------------------------------------------------------------------------- | -------------------------------- |
| Wails version           | Choose the stable version with required tray/shortcut support.                     | Phase 0                          |
| Android database layer  | Room over SQLite with explicit schema alignment.                                   | Phase 0                          |
| Sync hosting            | No sync server until local model is validated; later self-hostable Go service.     | Phase 4                          |
| Data encryption at rest | Use OS protections initially; assess encrypted SQLite if threat model requires it. | Before sync/public release       |
| Context history         | Append-only session context records.                                               | Phase 1–2                        |
| AI integration          | Exclude from MVP; later opt-in provider abstraction.                               | Post-MVP                         |
| Blocking support        | Platform-specific adapters, opt-in.                                                | Post-MVP                         |
| Open-source licence     | Choose after dependency and distribution review.                                   | Before public repository release |

**Immediate next steps**

1. Create the repository and document the product principles.
2. Define the first database migration for tasks, projects, inbox items and focus sessions.
3. Build desktop and Android shells with a shared visual language.
4. Implement one vertical slice: capture task → assign project → define next action → start session → save context → retrieve resume card.
5. Use the prototype personally for two weeks and record friction before expanding scope.

> **First engineering milestone: Capture to Resume**
>
> A task can be captured, assigned to a project, given a next action, worked on in a focus session, saved with context, and reopened after an application restart with a useful resume card. This is the first end-to-end acceptance test and should precede broad feature development.

## Appendix A. Initial repository structure

```text
chitta/
├── apps/
│   ├── desktop/
│   │   ├── frontend/
│   │   ├── backend/
│   │   └── build/
│   └── android/
│       ├── app/
│       └── core/
├── packages/
│   ├── contracts/
│   │   ├── openapi/
│   │   └── schemas/
│   └── domain-spec/
├── services/
│   └── sync/
├── docs/
│   ├── PRD.md
│   ├── ARCHITECTURE.md
│   ├── DATA_MODEL.md
│   └── ADR/
└── README.md
```

The sync service may be omitted in the earliest prototype. Keep contracts and data semantics documented so it can be introduced without redesigning the clients.

## Appendix B. Suggested initial issue breakdown

| Epic             | Initial issues                                                                                   |
| ---------------- | ------------------------------------------------------------------------------------------------ |
| Foundation       | Repo scaffolding; CI; desktop shell; Android shell; design tokens; SQLite migration framework.   |
| Capture          | Inbox entity; quick-capture UI; desktop shortcut; Android capture entry point; inbox processing. |
| Tasks            | Task repository; project repository; task editor; next-action UI; Today and Backlog views.       |
| Memory           | Markdown notes; daily journal; session context records; FTS5 search; export.                     |
| Focus            | Session state machine; timer display; persistence; pause/resume; session history.                |
| Resume           | Resume-card query; context summary UI; open questions; blockers; next-action persistence.        |
| Mobile companion | Compose navigation; task screens; local notifications; share sheet; widget spike.                |
| Sync             | Contract schemas; device identity; change log; pull/push cursors; retry queue; conflict UI.      |
| Release          | Backup/restore; packaging; accessibility review; crash recovery; user documentation.             |

## Appendix C. Glossary

| Term            | Meaning                                                                                        |
| --------------- | ---------------------------------------------------------------------------------------------- |
| External brain  | An external system for capturing and retrieving commitments, ideas and working context.        |
| Next action     | The smallest concrete step that can be taken to move a task forward.                           |
| Focus session   | A recorded period of work associated with a task or objective.                                 |
| Session context | Progress, decisions, blockers, open questions and next action associated with a session.       |
| Resume card     | A concise presentation of the latest known context for restarting work.                        |
| Local-first     | Core functionality and data remain available on the device without a network connection.       |
| Eventual sync   | Devices converge on shared data after connectivity returns, with conflicts handled explicitly. |
