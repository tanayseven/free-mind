//! "Drifted off" nudges: when no focus session is running and nothing has
//! moved for a while (the user's "distracted time", 5 minutes by default),
//! a gentle notification says how many of today's tasks are still open.
//!
//! "Moved" means a task was finished or a focus session started, paused,
//! resumed or ended, read from the database so it works whichever window or
//! device did it. Chitta starting, and the previous nudge, also count, so a
//! nudge repeats at most once per interval. No open tasks today: no nudge.

use rusqlite::Connection;

use crate::db::focus::{self, Session};
use crate::db::reminders::Notice;
use crate::db::settings::Preferences;
use crate::db::{tasks, Result};
use crate::focus::Status;

/// Remembers when Chitta started and when it last nudged.
pub struct Nudger {
    quiet_since: i64,
}

impl Nudger {
    pub fn new(now_ms: i64) -> Self {
        Self {
            quiet_since: now_ms,
        }
    }

    /// The nudge to show now, if one is due. `today` is the local date.
    pub fn check(
        &mut self,
        conn: &Connection,
        prefs: &Preferences,
        today: &str,
        now_ms: i64,
    ) -> Result<Option<Notice>> {
        if !prefs.nudge {
            return Ok(None);
        }
        let session = focus::active(conn, now_ms)?;
        if let Some(progress) = last_progress(conn)? {
            self.quiet_since = self.quiet_since.max(progress);
        }
        let pending = tasks::counts(conn, today)?.today;
        let due = should_nudge(
            now_ms,
            self.quiet_since,
            prefs.nudge_after_minutes,
            session.as_ref(),
            pending,
        );
        if !due {
            return Ok(None);
        }
        self.quiet_since = now_ms;
        Ok(Some(message(pending)))
    }
}

/// Pure rule: nothing running, something pending, and quiet for long enough.
pub fn should_nudge(
    now_ms: i64,
    quiet_since_ms: i64,
    after_minutes: u32,
    session: Option<&Session>,
    pending: i64,
) -> bool {
    let focusing = session.is_some_and(|s| s.status == Status::Running);
    let after_ms = i64::from(after_minutes.max(1)) * 60_000;
    !focusing && pending > 0 && now_ms - quiet_since_ms >= after_ms
}

pub fn message(pending: i64) -> Notice {
    Notice {
        title: if pending == 1 {
            "1 task is waiting for you today".into()
        } else {
            format!("{pending} tasks are waiting for you today")
        },
        body: "Pick one and start a short focus session. Even 10 minutes counts.".into(),
    }
}

/// When a task was last finished or a focus session last changed, in UTC
/// milliseconds.
fn last_progress(conn: &Connection) -> Result<Option<i64>> {
    let latest: Option<String> = conn.query_row(
        "SELECT max(at) FROM (
             SELECT max(completed_at) AS at FROM tasks
             UNION ALL SELECT max(updated_at) FROM focus_sessions
         )",
        [],
        |r| r.get(0),
    )?;
    Ok(latest
        .and_then(|at| chrono::DateTime::parse_from_rfc3339(&at).ok())
        .map(|at| at.timestamp_millis()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::tasks::TaskInput;
    use crate::db::Db;

    const MIN: i64 = 60_000;
    const DAY: &str = "2026-12-09";

    fn prefs(after: u32) -> Preferences {
        Preferences {
            nudge_after_minutes: after,
            ..Default::default()
        }
    }

    #[test]
    fn nudges_only_when_idle_long_enough_with_tasks_pending() {
        assert!(should_nudge(5 * MIN, 0, 5, None, 3));
        assert!(!should_nudge(5 * MIN - 1, 0, 5, None, 3));
        assert!(!should_nudge(60 * MIN, 0, 5, None, 0));
    }

    #[test]
    fn says_how_many_tasks_are_waiting() {
        assert_eq!(message(1).title, "1 task is waiting for you today");
        assert_eq!(message(4).title, "4 tasks are waiting for you today");
    }

    #[test]
    fn repeats_once_per_interval_and_stays_quiet_while_focusing() {
        let db = Db::open_in_memory().unwrap();
        let task = db
            .write(|tx, s| {
                tasks::create(
                    tx,
                    &TaskInput {
                        title: "Write report".into(),
                        due_date: Some(DAY.into()),
                        ..Default::default()
                    },
                    s,
                )
            })
            .unwrap();
        let start = chrono::Utc::now().timestamp_millis();
        let mut nudger = Nudger::new(start);
        let check = |n: &mut Nudger, at: i64| db.with(|c| n.check(c, &prefs(5), DAY, at)).unwrap();

        assert!(check(&mut nudger, start + 4 * MIN).is_none());
        let first = check(&mut nudger, start + 5 * MIN).unwrap();
        assert_eq!(first.title, "1 task is waiting for you today");
        // Not again straight away: the nudge itself starts a new interval.
        assert!(check(&mut nudger, start + 6 * MIN).is_none());
        assert!(check(&mut nudger, start + 10 * MIN).is_some());

        // Finishing the task leaves nothing pending.
        db.write(|tx, s| tasks::set_status(tx, &task.id, "done", s))
            .unwrap();
        assert!(check(&mut nudger, start + 60 * MIN).is_none());
    }

    #[test]
    fn turned_off_means_never() {
        let db = Db::open_in_memory().unwrap();
        let mut nudger = Nudger::new(0);
        let off = Preferences {
            nudge: false,
            ..Default::default()
        };
        assert!(db
            .with(|c| nudger.check(c, &off, DAY, 999 * MIN))
            .unwrap()
            .is_none());
    }
}
