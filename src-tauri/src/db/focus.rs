//! Focus sessions, session context (resume cards) and caught distractions.
//!
//! Every transition is written here before the frontend shows it (FR-04.4).
//! The state machine itself is `crate::focus`; this module loads and saves it.

use chrono::{DateTime, SecondsFormat, TimeZone, Utc};
use rusqlite::{params, Connection, OptionalExtension, Row, Transaction};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::inbox::{self, Capture};
use super::tasks::{self, clean};
use super::{new_id, Error, Result, Stamp};
use crate::focus::{Clock, EndReason, Millis, Status};

/// The longest session that can be planned: ten hours.
const MAX_PLANNED_MINUTES: i64 = 600;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: String,
    pub task_id: Option<String>,
    pub task_title: Option<String>,
    /// The task's next action, shown under the timer.
    pub next_action: Option<String>,
    pub objective: Option<String>,
    pub status: Status,
    pub planned_ms: Option<Millis>,
    pub started_at: String,
    pub ended_at: Option<String>,
    pub accumulated_ms: Millis,
    pub last_resumed_at: Option<String>,
    pub end_reason: Option<EndReason>,
    pub block_sites: bool,
    /// Focused time when this was read.
    pub elapsed_ms: Millis,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartInput {
    #[serde(default)]
    pub task_id: Option<String>,
    #[serde(default)]
    pub objective: Option<String>,
    /// `None` for an open-ended session.
    #[serde(default)]
    pub planned_minutes: Option<i64>,
    #[serde(default)]
    pub block_sites: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Context {
    pub id: String,
    pub session_id: Option<String>,
    pub task_id: Option<String>,
    pub progress: Option<String>,
    pub decisions: Option<String>,
    pub blockers: Option<String>,
    pub open_questions: Option<String>,
    pub next_action: Option<String>,
    pub created_at: String,
}

/// What the user fills in on pause, stop or end, or when editing a resume
/// card. Every field is optional (FR-06.2).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextInput {
    #[serde(default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub task_id: Option<String>,
    #[serde(default)]
    pub progress: Option<String>,
    #[serde(default)]
    pub decisions: Option<String>,
    #[serde(default)]
    pub blockers: Option<String>,
    #[serde(default)]
    pub open_questions: Option<String>,
    #[serde(default)]
    pub next_action: Option<String>,
}

/// Where the user left off on a task (FR-06.4).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumeCard {
    pub task_id: String,
    pub task_title: String,
    pub next_action: Option<String>,
    /// The newest saved context, if any.
    pub context: Option<Context>,
    /// When the last session on the task ended, or `None` if one is open.
    pub last_focused_at: Option<String>,
    pub sessions: i64,
    pub focused_ms: Millis,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Distraction {
    pub id: String,
    pub session_id: String,
    pub text: String,
    pub reviewed_at: Option<String>,
    pub inbox_item_id: Option<String>,
    pub created_at: String,
}

pub fn to_millis(time: &str) -> Result<Millis> {
    DateTime::parse_from_rfc3339(time)
        .map(|t| t.timestamp_millis())
        .map_err(|_| Error::Invalid(format!("Not a timestamp: {time}")))
}

pub fn from_millis(ms: Millis) -> String {
    Utc.timestamp_millis_opt(ms)
        .single()
        .unwrap_or_default()
        .to_rfc3339_opts(SecondsFormat::Millis, true)
}

const SESSION_COLUMNS: &str = "s.id, s.task_id, t.title, t.next_action, s.objective, s.status,
    s.planned_ms, s.started_at, s.ended_at, s.accumulated_ms, s.last_resumed_at, s.end_reason,
    s.block_sites";
const SESSION_FROM: &str =
    "focus_sessions s LEFT JOIN tasks t ON t.id = s.task_id AND t.deleted_at IS NULL";

fn parse<T: for<'de> Deserialize<'de>>(value: Option<String>) -> Option<T> {
    value.and_then(|v| serde_json::from_value(serde_json::Value::String(v)).ok())
}

fn session_row(row: &Row) -> rusqlite::Result<Session> {
    let status: String = row.get(5)?;
    Ok(Session {
        id: row.get(0)?,
        task_id: row.get(1)?,
        task_title: row.get(2)?,
        next_action: row.get(3)?,
        objective: row.get(4)?,
        status: parse(Some(status)).unwrap_or(Status::Ended),
        planned_ms: row.get(6)?,
        started_at: row.get(7)?,
        ended_at: row.get(8)?,
        accumulated_ms: row.get(9)?,
        last_resumed_at: row.get(10)?,
        end_reason: parse(row.get(11)?),
        block_sites: row.get(12)?,
        elapsed_ms: 0,
    })
}

impl Session {
    pub fn clock(&self) -> Result<Clock> {
        Ok(Clock {
            status: self.status,
            planned_ms: self.planned_ms,
            started_at: to_millis(&self.started_at)?,
            accumulated_ms: self.accumulated_ms,
            last_resumed_at: self.last_resumed_at.as_deref().map(to_millis).transpose()?,
            ended_at: self.ended_at.as_deref().map(to_millis).transpose()?,
            end_reason: self.end_reason,
        })
    }

    fn with_elapsed(mut self, now: Millis) -> Result<Self> {
        self.elapsed_ms = self.clock()?.elapsed(now);
        Ok(self)
    }
}

fn status_name(status: Status) -> &'static str {
    match status {
        Status::Running => "running",
        Status::Paused => "paused",
        Status::Ended => "ended",
    }
}

fn reason_name(reason: EndReason) -> &'static str {
    match reason {
        EndReason::Completed => "completed",
        EndReason::Stopped => "stopped",
        EndReason::Interrupted => "interrupted",
    }
}

/// `now` is when it's read, to work out the elapsed time.
pub fn get(conn: &Connection, id: &str, now: Millis) -> Result<Session> {
    conn.query_row(
        &format!(
            "SELECT {SESSION_COLUMNS} FROM {SESSION_FROM} WHERE s.id = ?1 AND s.deleted_at IS NULL"
        ),
        [id],
        session_row,
    )?
    .with_elapsed(now)
}

/// The session that's running or paused, if any.
pub fn active(conn: &Connection, now: Millis) -> Result<Option<Session>> {
    conn.query_row(
        &format!(
            "SELECT {SESSION_COLUMNS} FROM {SESSION_FROM}
             WHERE s.status != 'ended' AND s.deleted_at IS NULL"
        ),
        [],
        session_row,
    )
    .optional()?
    .map(|s| s.with_elapsed(now))
    .transpose()
}

pub fn start(tx: &Transaction, input: &StartInput, stamp: &Stamp) -> Result<Session> {
    let now = to_millis(&stamp.now)?;
    if active(tx, now)?.is_some() {
        return Err(Error::Invalid(
            "A focus session is already open. Finish it before starting another.".into(),
        ));
    }
    let task_id = clean(&input.task_id);
    let objective = clean(&input.objective);
    if task_id.is_none() && objective.is_none() {
        return Err(Error::Invalid(
            "Pick a task, or write what you'll focus on".into(),
        ));
    }
    if let Some(minutes) = input.planned_minutes {
        if !(1..=MAX_PLANNED_MINUTES).contains(&minutes) {
            return Err(Error::Invalid(
                "A session can be 1 minute to 10 hours long".into(),
            ));
        }
    }
    let task = task_id
        .as_deref()
        .map(|id| tasks::get(tx, id))
        .transpose()?;
    let clock = Clock::start(now, input.planned_minutes.map(|m| m * 60_000));
    let id = new_id();
    tx.execute(
        "INSERT INTO focus_sessions (id, task_id, objective, status, planned_ms, started_at,
             accumulated_ms, last_resumed_at, block_sites, created_at, updated_at, device_id)
         VALUES (?1, ?2, ?3, 'running', ?4, ?5, 0, ?5, ?6, ?5, ?5, ?7)",
        params![
            id,
            task_id,
            objective,
            clock.planned_ms,
            stamp.now,
            input.block_sites,
            stamp.device_id
        ],
    )?;
    if let Some(task) = task {
        tasks::log_event(
            tx,
            &task.id,
            "focusStarted",
            json!({ "sessionId": id }),
            stamp,
        )?;
        // Working on it now, so it belongs in Today.
        if task.status == "todo" || task.status == "waiting" {
            tasks::set_status(tx, &task.id, "doing", stamp)?;
        }
    }
    get(tx, &id, now)
}

/// Writes the clock back after a transition.
fn save_clock(tx: &Transaction, id: &str, clock: &Clock, stamp: &Stamp) -> Result<()> {
    tx.execute(
        "UPDATE focus_sessions SET status = ?2, accumulated_ms = ?3, last_resumed_at = ?4,
             ended_at = ?5, end_reason = ?6, updated_at = ?7, device_id = ?8,
             version = version + 1
         WHERE id = ?1",
        params![
            id,
            status_name(clock.status),
            clock.accumulated_ms,
            clock.last_resumed_at.map(from_millis),
            clock.ended_at.map(from_millis),
            clock.end_reason.map(reason_name),
            stamp.now,
            stamp.device_id
        ],
    )?;
    Ok(())
}

fn transition(
    tx: &Transaction,
    id: &str,
    stamp: &Stamp,
    apply: impl FnOnce(&mut Clock, Millis) -> std::result::Result<(), crate::focus::TransitionError>,
) -> Result<Session> {
    let now = to_millis(&stamp.now)?;
    let session = get(tx, id, now)?;
    let mut clock = session.clock()?;
    apply(&mut clock, now).map_err(|e| Error::Invalid(e.to_string()))?;
    save_clock(tx, id, &clock, stamp)?;
    get(tx, id, now)
}

pub fn pause(tx: &Transaction, id: &str, stamp: &Stamp) -> Result<Session> {
    transition(tx, id, stamp, |c, now| c.pause(now))
}

pub fn resume(tx: &Transaction, id: &str, stamp: &Stamp) -> Result<Session> {
    transition(tx, id, stamp, |c, now| c.resume(now))
}

/// Ends the session, and with `complete_task` marks its task done too.
pub fn end(
    tx: &Transaction,
    id: &str,
    reason: EndReason,
    complete_task: bool,
    stamp: &Stamp,
) -> Result<Session> {
    let session = transition(tx, id, stamp, |c, now| c.end(now, reason))?;
    if let Some(task_id) = &session.task_id {
        tasks::log_event(
            tx,
            task_id,
            "focusEnded",
            json!({ "sessionId": id, "reason": reason, "focusedMs": session.elapsed_ms }),
            stamp,
        )?;
        if complete_task {
            tasks::set_status(tx, task_id, "done", stamp)?;
        }
    }
    let now = to_millis(&stamp.now)?;
    get(tx, id, now)
}

const CONTEXT_COLUMNS: &str = "id, session_id, task_id, progress, decisions, blockers,
    open_questions, next_action, created_at";

fn context_row(row: &Row) -> rusqlite::Result<Context> {
    Ok(Context {
        id: row.get(0)?,
        session_id: row.get(1)?,
        task_id: row.get(2)?,
        progress: row.get(3)?,
        decisions: row.get(4)?,
        blockers: row.get(5)?,
        open_questions: row.get(6)?,
        next_action: row.get(7)?,
        created_at: row.get(8)?,
    })
}

/// Appends a context (contexts are never edited, FR-06.3) and sets the task's
/// next action from it. Returns `None`, saving nothing, when every field is blank.
pub fn save_context(
    tx: &Transaction,
    input: &ContextInput,
    stamp: &Stamp,
) -> Result<Option<Context>> {
    let session_id = clean(&input.session_id);
    let mut task_id = clean(&input.task_id);
    if let Some(sid) = &session_id {
        let session = get(tx, sid, to_millis(&stamp.now)?)?;
        if task_id.is_none() {
            task_id = session.task_id;
        }
    }
    if session_id.is_none() && task_id.is_none() {
        return Err(Error::Invalid(
            "A context belongs to a session or a task".into(),
        ));
    }
    if let Some(id) = &task_id {
        tasks::get(tx, id)?;
    }
    let fields = [
        clean(&input.progress),
        clean(&input.decisions),
        clean(&input.blockers),
        clean(&input.open_questions),
        clean(&input.next_action),
    ];
    if fields.iter().all(Option::is_none) {
        return Ok(None);
    }
    let [progress, decisions, blockers, open_questions, next_action] = fields;
    let id = new_id();
    tx.execute(
        "INSERT INTO session_contexts (id, session_id, task_id, progress, decisions, blockers,
             open_questions, next_action, created_at, updated_at, device_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9, ?10)",
        params![
            id,
            session_id,
            task_id,
            progress,
            decisions,
            blockers,
            open_questions,
            next_action,
            stamp.now,
            stamp.device_id
        ],
    )?;
    if let Some(task_id) = &task_id {
        tasks::set_next_action(tx, task_id, &next_action, stamp)?;
    }
    Ok(Some(tx.query_row(
        &format!("SELECT {CONTEXT_COLUMNS} FROM session_contexts WHERE id = ?1"),
        [&id],
        context_row,
    )?))
}

/// The newest context for a task: what pre-fills the next form.
pub fn latest_context(conn: &Connection, task_id: &str) -> Result<Option<Context>> {
    Ok(conn
        .query_row(
            &format!(
                "SELECT {CONTEXT_COLUMNS} FROM session_contexts
                 WHERE task_id = ?1 AND deleted_at IS NULL
                 ORDER BY created_at DESC, rowid DESC LIMIT 1"
            ),
            [task_id],
            context_row,
        )
        .optional()?)
}

/// Every saved context for a task, newest first.
pub fn contexts(conn: &Connection, task_id: &str) -> Result<Vec<Context>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {CONTEXT_COLUMNS} FROM session_contexts
         WHERE task_id = ?1 AND deleted_at IS NULL
         ORDER BY created_at DESC, rowid DESC"
    ))?;
    let rows = stmt.query_map([task_id], context_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// The resume card for a task, or `None` if it was never focused on and has no
/// saved context.
pub fn resume_card(conn: &Connection, task_id: &str, now: Millis) -> Result<Option<ResumeCard>> {
    let task = tasks::get(conn, task_id)?;
    let context = latest_context(conn, task_id)?;
    let (sessions, last_ended, open): (i64, Option<String>, i64) = conn.query_row(
        "SELECT count(*), max(ended_at), sum(status != 'ended') FROM focus_sessions
         WHERE task_id = ?1 AND deleted_at IS NULL",
        [task_id],
        |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get::<_, Option<i64>>(2)?.unwrap_or(0),
            ))
        },
    )?;
    if sessions == 0 && context.is_none() {
        return Ok(None);
    }
    let mut focused_ms = 0;
    let mut stmt = conn.prepare(&format!(
        "SELECT {SESSION_COLUMNS} FROM {SESSION_FROM}
         WHERE s.task_id = ?1 AND s.deleted_at IS NULL"
    ))?;
    for session in stmt.query_map([task_id], session_row)? {
        focused_ms += session?.clock()?.elapsed(now);
    }
    Ok(Some(ResumeCard {
        task_id: task.id,
        task_title: task.title,
        next_action: task.next_action,
        context,
        last_focused_at: if open > 0 { None } else { last_ended },
        sessions,
        focused_ms,
    }))
}

/// Resume cards for open tasks with saved context, most recently left first.
pub fn recent_cards(conn: &Connection, limit: i64, now: Millis) -> Result<Vec<ResumeCard>> {
    let mut stmt = conn.prepare(
        "SELECT c.task_id FROM session_contexts c
         JOIN tasks t ON t.id = c.task_id
         WHERE c.deleted_at IS NULL AND t.deleted_at IS NULL AND t.archived_at IS NULL
             AND t.status != 'done'
         GROUP BY c.task_id ORDER BY max(c.created_at) DESC LIMIT ?1",
    )?;
    let ids = stmt
        .query_map([limit], |r| r.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut cards = Vec::new();
    for id in ids {
        cards.extend(resume_card(conn, &id, now)?);
    }
    Ok(cards)
}

const DISTRACTION_COLUMNS: &str = "id, session_id, text, reviewed_at, inbox_item_id, created_at";

fn distraction_row(row: &Row) -> rusqlite::Result<Distraction> {
    Ok(Distraction {
        id: row.get(0)?,
        session_id: row.get(1)?,
        text: row.get(2)?,
        reviewed_at: row.get(3)?,
        inbox_item_id: row.get(4)?,
        created_at: row.get(5)?,
    })
}

fn get_distraction(conn: &Connection, id: &str) -> Result<Distraction> {
    Ok(conn.query_row(
        &format!(
            "SELECT {DISTRACTION_COLUMNS} FROM distractions WHERE id = ?1 AND deleted_at IS NULL"
        ),
        [id],
        distraction_row,
    )?)
}

/// Saves a stray thought without leaving the session (FR-05.1). Links are kept
/// as text and never opened.
pub fn catch_distraction(
    tx: &Transaction,
    session_id: &str,
    text: &str,
    stamp: &Stamp,
) -> Result<Distraction> {
    let text = text.trim();
    if text.is_empty() {
        return Err(Error::Invalid("Write the thought down first".into()));
    }
    get(tx, session_id, to_millis(&stamp.now)?)?;
    let id = new_id();
    tx.execute(
        "INSERT INTO distractions (id, session_id, text, created_at, updated_at, device_id)
         VALUES (?1, ?2, ?3, ?4, ?4, ?5)",
        params![id, session_id, text, stamp.now, stamp.device_id],
    )?;
    get_distraction(tx, &id)
}

/// A session's distractions, oldest first.
pub fn distractions(conn: &Connection, session_id: &str) -> Result<Vec<Distraction>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {DISTRACTION_COLUMNS} FROM distractions
         WHERE session_id = ?1 AND deleted_at IS NULL ORDER BY created_at, rowid"
    ))?;
    let rows = stmt.query_map([session_id], distraction_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Sends a distraction to the inbox, or with `to_inbox` false dismisses it.
pub fn review_distraction(
    tx: &Transaction,
    id: &str,
    to_inbox: bool,
    stamp: &Stamp,
) -> Result<Distraction> {
    let distraction = get_distraction(tx, id)?;
    if distraction.reviewed_at.is_some() {
        return Ok(distraction);
    }
    let inbox_id = if to_inbox {
        let item = inbox::capture(
            tx,
            &Capture {
                kind: "idea".into(),
                title: distraction.text.clone(),
                body: None,
            },
            stamp,
        )?;
        Some(item.id)
    } else {
        None
    };
    tx.execute(
        "UPDATE distractions SET reviewed_at = ?2, inbox_item_id = ?3, updated_at = ?2,
             device_id = ?4, version = version + 1
         WHERE id = ?1",
        params![id, stamp.now, inbox_id, stamp.device_id],
    )?;
    get_distraction(tx, id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::tasks::TaskInput;
    use crate::db::Db;

    const MIN: Millis = 60_000;
    const T0: Millis = 1_800_000_000_000;

    /// Runs `f` in a transaction as if the time were `at`.
    fn at<T>(db: &Db, at: Millis, f: impl FnOnce(&Transaction, &Stamp) -> Result<T>) -> T {
        db.with(|c| {
            let tx = c.transaction()?;
            let stamp = Stamp {
                device_id: db.device_id().into(),
                now: from_millis(at),
            };
            let value = f(&tx, &stamp)?;
            tx.commit()?;
            Ok::<_, Error>(value)
        })
        .unwrap()
    }

    fn task(db: &Db, title: &str, next: Option<&str>) -> String {
        at(db, T0 - MIN, |tx, s| {
            tasks::create(
                tx,
                &TaskInput {
                    title: title.into(),
                    next_action: next.map(Into::into),
                    ..Default::default()
                },
                s,
            )
        })
        .id
    }

    fn start_on(db: &Db, task_id: &str, minutes: Option<i64>, when: Millis) -> Session {
        at(db, when, |tx, s| {
            start(
                tx,
                &StartInput {
                    task_id: Some(task_id.into()),
                    planned_minutes: minutes,
                    ..Default::default()
                },
                s,
            )
        })
    }

    #[test]
    fn times_round_trip() {
        assert_eq!(to_millis(&from_millis(T0 + 123)).unwrap(), T0 + 123);
    }

    #[test]
    fn a_session_runs_pauses_resumes_and_ends() {
        let db = Db::open_in_memory().unwrap();
        let t = task(&db, "Write report", Some("Outline section 2"));
        let s = start_on(&db, &t, Some(25), T0);
        assert_eq!(s.status, Status::Running);
        assert_eq!(s.task_title.as_deref(), Some("Write report"));
        assert_eq!(s.next_action.as_deref(), Some("Outline section 2"));
        assert_eq!(s.planned_ms, Some(25 * MIN));

        let p = at(&db, T0 + 10 * MIN, |tx, st| pause(tx, &s.id, st));
        assert_eq!(p.status, Status::Paused);
        assert_eq!(p.elapsed_ms, 10 * MIN);

        let r = at(&db, T0 + 30 * MIN, |tx, st| resume(tx, &s.id, st));
        assert_eq!(r.elapsed_ms, 10 * MIN);

        let e = at(&db, T0 + 35 * MIN, |tx, st| {
            end(tx, &s.id, EndReason::Completed, false, st)
        });
        assert_eq!(e.status, Status::Ended);
        assert_eq!(e.end_reason, Some(EndReason::Completed));
        assert_eq!(e.elapsed_ms, 15 * MIN);
        assert!(db.with(|c| active(c, T0 + 40 * MIN)).unwrap().is_none());
    }

    #[test]
    fn starting_moves_the_task_to_doing_and_logs_it() {
        let db = Db::open_in_memory().unwrap();
        let t = task(&db, "Taxes", None);
        start_on(&db, &t, None, T0);
        let task = db.with(|c| tasks::get(c, &t)).unwrap();
        assert_eq!(task.status, "doing");
        let kinds: Vec<String> = db
            .with(|c| tasks::events(c, &t))
            .unwrap()
            .into_iter()
            .map(|e| e.kind)
            .collect();
        assert!(kinds.contains(&"focusStarted".to_string()));
    }

    #[test]
    fn only_one_session_is_open_at_a_time() {
        let db = Db::open_in_memory().unwrap();
        let t = task(&db, "A", None);
        start_on(&db, &t, None, T0);
        let err = db
            .write(|tx, s| {
                start(
                    tx,
                    &StartInput {
                        objective: Some("B".into()),
                        ..Default::default()
                    },
                    s,
                )
            })
            .unwrap_err();
        assert!(err.contains("already open"), "{err}");
    }

    #[test]
    fn start_validates_its_input() {
        let db = Db::open_in_memory().unwrap();
        let empty = db.write(|tx, s| start(tx, &StartInput::default(), s));
        assert!(empty.unwrap_err().contains("Pick a task"));
        let too_long = db.write(|tx, s| {
            start(
                tx,
                &StartInput {
                    objective: Some("Read".into()),
                    planned_minutes: Some(0),
                    ..Default::default()
                },
                s,
            )
        });
        assert!(too_long.is_err());
        // An objective alone is enough.
        let s = db
            .write(|tx, s| {
                start(
                    tx,
                    &StartInput {
                        objective: Some("Clear email".into()),
                        planned_minutes: Some(10),
                        ..Default::default()
                    },
                    s,
                )
            })
            .unwrap();
        assert_eq!(s.task_id, None);
    }

    #[test]
    fn a_session_survives_a_restart_with_the_right_elapsed_time() {
        let dir = std::env::temp_dir().join(format!("chitta-focus-{}", new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(crate::db::FILE_NAME);

        let db = Db::open(&path).unwrap();
        let t = task(&db, "Deep work", None);
        let s = start_on(&db, &t, Some(50), T0);
        at(&db, T0 + 5 * MIN, |tx, st| pause(tx, &s.id, st));
        at(&db, T0 + 8 * MIN, |tx, st| resume(tx, &s.id, st));
        drop(db); // the app is killed

        let db = Db::open(&path).unwrap();
        let open = db.with(|c| active(c, T0 + 20 * MIN)).unwrap().unwrap();
        assert_eq!(open.id, s.id);
        assert_eq!(open.status, Status::Running);
        assert_eq!(open.elapsed_ms, 17 * MIN);
        let ended = at(&db, T0 + 20 * MIN, |tx, st| {
            end(tx, &s.id, EndReason::Interrupted, false, st)
        });
        assert_eq!(ended.end_reason, Some(EndReason::Interrupted));
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn saving_context_appends_and_updates_the_next_action() {
        let db = Db::open_in_memory().unwrap();
        let t = task(&db, "Refactor parser", Some("Read the old code"));
        let s = start_on(&db, &t, Some(25), T0);
        at(&db, T0 + 25 * MIN, |tx, st| {
            end(tx, &s.id, EndReason::Completed, false, st)
        });
        let first = at(&db, T0 + 26 * MIN, |tx, st| {
            save_context(
                tx,
                &ContextInput {
                    session_id: Some(s.id.clone()),
                    progress: Some("Split the lexer out".into()),
                    open_questions: Some("Keep the old API?".into()),
                    next_action: Some("Write lexer tests".into()),
                    ..Default::default()
                },
                st,
            )
        })
        .unwrap();
        // The task came from the session.
        assert_eq!(first.task_id.as_deref(), Some(t.as_str()));
        let task = db.with(|c| tasks::get(c, &t)).unwrap();
        assert_eq!(task.next_action.as_deref(), Some("Write lexer tests"));

        // An edit from the resume card is a new revision.
        at(&db, T0 + 60 * MIN, |tx, st| {
            save_context(
                tx,
                &ContextInput {
                    task_id: Some(t.clone()),
                    progress: Some("Lexer tests pass".into()),
                    ..Default::default()
                },
                st,
            )
        });
        let all = db.with(|c| contexts(c, &t)).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].progress.as_deref(), Some("Lexer tests pass"));
        assert_eq!(all[1].progress.as_deref(), Some("Split the lexer out"));
        // A blank next action leaves the task's alone.
        let task = db.with(|c| tasks::get(c, &t)).unwrap();
        assert_eq!(task.next_action.as_deref(), Some("Write lexer tests"));
    }

    #[test]
    fn a_blank_context_saves_nothing() {
        let db = Db::open_in_memory().unwrap();
        let t = task(&db, "X", None);
        let saved = db
            .write(|tx, s| {
                save_context(
                    tx,
                    &ContextInput {
                        task_id: Some(t.clone()),
                        progress: Some("  ".into()),
                        ..Default::default()
                    },
                    s,
                )
            })
            .unwrap();
        assert!(saved.is_none());
        assert!(db.with(|c| contexts(c, &t)).unwrap().is_empty());
    }

    #[test]
    fn the_resume_card_shows_where_the_user_left_off() {
        let db = Db::open_in_memory().unwrap();
        let t = task(&db, "Thesis", None);
        assert!(db.with(|c| resume_card(c, &t, T0)).unwrap().is_none());

        let s = start_on(&db, &t, Some(25), T0);
        let card = db
            .with(|c| resume_card(c, &t, T0 + 5 * MIN))
            .unwrap()
            .unwrap();
        assert_eq!(card.last_focused_at, None, "still open");
        assert_eq!(card.focused_ms, 5 * MIN);

        at(&db, T0 + 20 * MIN, |tx, st| {
            end(tx, &s.id, EndReason::Stopped, false, st)
        });
        at(&db, T0 + 21 * MIN, |tx, st| {
            save_context(
                tx,
                &ContextInput {
                    session_id: Some(s.id.clone()),
                    blockers: Some("Waiting on data".into()),
                    next_action: Some("Email Sam".into()),
                    ..Default::default()
                },
                st,
            )
        });
        let card = db
            .with(|c| resume_card(c, &t, T0 + 90 * MIN))
            .unwrap()
            .unwrap();
        assert_eq!(card.next_action.as_deref(), Some("Email Sam"));
        assert_eq!(
            card.context.unwrap().blockers.as_deref(),
            Some("Waiting on data")
        );
        assert_eq!(card.last_focused_at, Some(from_millis(T0 + 20 * MIN)));
        assert_eq!(card.sessions, 1);
        assert_eq!(card.focused_ms, 20 * MIN);

        let recent = db.with(|c| recent_cards(c, 5, T0)).unwrap();
        assert_eq!(recent.len(), 1);
        // Done tasks drop off Home.
        db.write(|tx, s| tasks::set_status(tx, &t, "done", s))
            .unwrap();
        assert!(db.with(|c| recent_cards(c, 5, T0)).unwrap().is_empty());
    }

    #[test]
    fn ending_can_complete_the_task() {
        let db = Db::open_in_memory().unwrap();
        let t = task(&db, "Ship it", None);
        let s = start_on(&db, &t, None, T0);
        at(&db, T0 + MIN, |tx, st| {
            end(tx, &s.id, EndReason::Completed, true, st)
        });
        let task = db.with(|c| tasks::get(c, &t)).unwrap();
        assert_eq!(task.status, "done");
    }

    #[test]
    fn distractions_are_caught_then_sent_to_the_inbox_or_dismissed() {
        let db = Db::open_in_memory().unwrap();
        let t = task(&db, "Focus", None);
        let s = start_on(&db, &t, Some(25), T0);
        let a = at(&db, T0 + MIN, |tx, st| {
            catch_distraction(tx, &s.id, " Look up https://example.com ", st)
        });
        let b = at(&db, T0 + 2 * MIN, |tx, st| {
            catch_distraction(tx, &s.id, "Buy milk", st)
        });
        assert_eq!(a.text, "Look up https://example.com");
        assert!(db
            .write(|tx, st| catch_distraction(tx, &s.id, "  ", st))
            .is_err());

        let sent = db
            .write(|tx, st| review_distraction(tx, &b.id, true, st))
            .unwrap();
        assert!(sent.inbox_item_id.is_some());
        let dismissed = db
            .write(|tx, st| review_distraction(tx, &a.id, false, st))
            .unwrap();
        assert!(dismissed.reviewed_at.is_some());
        assert_eq!(dismissed.inbox_item_id, None);

        let inbox = db.with(|c| inbox::list(c)).unwrap();
        assert_eq!(inbox.len(), 1);
        assert_eq!(inbox[0].title, "Buy milk");
        assert_eq!(db.with(|c| distractions(c, &s.id)).unwrap().len(), 2);
    }

    #[test]
    fn contexts_are_searchable_under_their_task() {
        let db = Db::open_in_memory().unwrap();
        let t = task(&db, "Budget", None);
        db.write(|tx, s| {
            save_context(
                tx,
                &ContextInput {
                    task_id: Some(t.clone()),
                    decisions: Some("Use quarterly figures".into()),
                    ..Default::default()
                },
                s,
            )
        })
        .unwrap();
        let hits = db
            .with(|c| crate::db::search::search(c, "quarterly", 10))
            .unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].entity, "context");
        assert_eq!(hits[0].id, t);

        db.write(|tx, s| tasks::delete(tx, &t, s)).unwrap();
        let hits = db
            .with(|c| crate::db::search::search(c, "quarterly", 10))
            .unwrap();
        assert!(hits.is_empty());
    }
}
