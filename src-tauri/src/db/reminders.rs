//! Reminders (FR-08.2): each fires once at its time, or at the next start if
//! Chitta was closed then. Also the once-a-day "due today" note.

use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, Row, Transaction};
use serde::Serialize;

use super::settings::{self, Preferences};
use super::tasks::{self, clean};
use super::{new_id, Error, Result, Stamp};

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reminder {
    pub id: String,
    pub task_id: Option<String>,
    pub title: String,
    /// UTC, RFC 3339.
    pub fire_at: String,
    pub delivered_at: Option<String>,
}

/// Something to show the user now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub title: String,
    pub body: String,
}

/// The local hour of the morning "due today" note.
pub const DUE_HOUR: u32 = 9;
const DUE_NOTIFIED: &str = "due_notified_date";

const COLUMNS: &str = "id, target_id, title, fire_at, delivered_at";

fn from_row(row: &Row) -> rusqlite::Result<Reminder> {
    Ok(Reminder {
        id: row.get(0)?,
        task_id: row.get(1)?,
        title: row.get(2)?,
        fire_at: row.get(3)?,
        delivered_at: row.get(4)?,
    })
}

fn get(conn: &Connection, id: &str) -> Result<Reminder> {
    Ok(conn.query_row(
        &format!("SELECT {COLUMNS} FROM reminders WHERE id = ?1 AND deleted_at IS NULL"),
        [id],
        from_row,
    )?)
}

/// A reminder about a task at `fire_at` (any RFC 3339 time). The title
/// defaults to the task's.
pub fn create(
    tx: &Transaction,
    task_id: &str,
    fire_at: &str,
    title: Option<String>,
    stamp: &Stamp,
) -> Result<Reminder> {
    let task = tasks::get(tx, task_id)?;
    let at = DateTime::parse_from_rfc3339(fire_at)
        .map_err(|_| Error::Invalid("Pick a date and time for the reminder".into()))?
        .with_timezone(&Utc)
        .to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    let title = clean(&title).unwrap_or(task.title);
    let id = new_id();
    tx.execute(
        "INSERT INTO reminders (id, target_type, target_id, title, fire_at, created_at,
             updated_at, device_id)
         VALUES (?1, 'task', ?2, ?3, ?4, ?5, ?5, ?6)",
        params![id, task_id, title, at, stamp.now, stamp.device_id],
    )?;
    get(tx, &id)
}

/// A task's reminders, soonest first, delivered ones included.
pub fn for_task(conn: &Connection, task_id: &str) -> Result<Vec<Reminder>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM reminders
         WHERE target_type = 'task' AND target_id = ?1 AND deleted_at IS NULL
         ORDER BY fire_at"
    ))?;
    let rows = stmt.query_map([task_id], from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn delete(tx: &Transaction, id: &str, stamp: &Stamp) -> Result<()> {
    get(tx, id)?;
    tx.execute(
        "UPDATE reminders SET deleted_at = ?2, updated_at = ?2, device_id = ?3,
             version = version + 1
         WHERE id = ?1",
        params![id, stamp.now, stamp.device_id],
    )?;
    Ok(())
}

/// What to show now: reminders that are due, and once a day after
/// [`DUE_HOUR`] a single note listing the tasks due today. Everything returned
/// is marked as delivered, so nothing repeats (FR-08.4). A turned-off kind is
/// still marked, so turning it back on doesn't release a backlog.
///
/// `today` and `hour` are local; `stamp.now` is UTC.
pub fn collect(tx: &Transaction, today: &str, hour: u32, stamp: &Stamp) -> Result<Vec<Notice>> {
    let mut notices = collect_reminders(tx, stamp)?;
    notices.extend(collect_due(tx, today, hour, stamp)?);
    Ok(notices)
}

/// The SQL condition for a reminder still waiting to fire: not delivered, not
/// deleted, and not about a task that's done or deleted.
const WAITING: &str = "delivered_at IS NULL AND deleted_at IS NULL
    AND NOT EXISTS (SELECT 1 FROM tasks t WHERE t.id = r.target_id
        AND (t.deleted_at IS NOT NULL OR t.status = 'done'))";

/// Reminders that are due now, marked as delivered.
pub fn collect_reminders(tx: &Transaction, stamp: &Stamp) -> Result<Vec<Notice>> {
    let prefs: Preferences = settings::preferences(tx)?;
    let mut stmt = tx.prepare(&format!(
        "SELECT {COLUMNS} FROM reminders r WHERE {WAITING} AND fire_at <= ?1 ORDER BY fire_at"
    ))?;
    let due: Vec<Reminder> = stmt
        .query_map([&stamp.now], from_row)?
        .collect::<rusqlite::Result<_>>()?;
    drop(stmt);
    let ids: Vec<String> = due.iter().map(|r| r.id.clone()).collect();
    mark_delivered(tx, &ids, stamp)?;
    Ok(if prefs.notify_reminders {
        due.into_iter()
            .map(|r| Notice {
                title: "Reminder".into(),
                body: r.title,
            })
            .collect()
    } else {
        Vec::new()
    })
}

/// Every reminder still waiting to fire, soonest first: what Android hands to
/// its alarm manager, which delivers them while Chitta isn't running.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn pending(conn: &Connection) -> Result<Vec<Reminder>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM reminders r WHERE {WAITING} ORDER BY fire_at"
    ))?;
    let rows = stmt.query_map([], from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Records reminders as delivered. Ids that are unknown or already delivered
/// are skipped.
pub fn mark_delivered(tx: &Transaction, ids: &[String], stamp: &Stamp) -> Result<()> {
    for id in ids {
        tx.execute(
            "UPDATE reminders SET delivered_at = ?2, updated_at = ?2, device_id = ?3,
                 version = version + 1
             WHERE id = ?1 AND delivered_at IS NULL",
            params![id, stamp.now, stamp.device_id],
        )?;
    }
    Ok(())
}

/// Once a day after [`DUE_HOUR`], a single note listing the tasks due today.
pub fn collect_due(tx: &Transaction, today: &str, hour: u32, stamp: &Stamp) -> Result<Vec<Notice>> {
    let prefs: Preferences = settings::preferences(tx)?;
    let mut notices = Vec::new();
    let notified: Option<String> = settings::get(tx, DUE_NOTIFIED)?;
    if hour >= DUE_HOUR && notified.as_deref() != Some(today) {
        settings::set(tx, DUE_NOTIFIED, &today, &stamp.now)?;
        let mut stmt = tx.prepare(
            "SELECT title FROM tasks WHERE deleted_at IS NULL AND archived_at IS NULL
                 AND status != 'done' AND due_date = ?1
             ORDER BY created_at",
        )?;
        let titles: Vec<String> = stmt
            .query_map([today], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        if prefs.notify_due && !titles.is_empty() {
            notices.push(Notice {
                title: if titles.len() == 1 {
                    "Due today".into()
                } else {
                    format!("{} things due today", titles.len())
                },
                body: titles.join(", "),
            });
        }
    }
    Ok(notices)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::tasks::TaskInput;
    use crate::db::Db;

    const DAY: &str = "2026-12-09";

    fn at<T>(db: &Db, now: &str, f: impl FnOnce(&Transaction, &Stamp) -> Result<T>) -> T {
        db.with(|c| {
            let tx = c.transaction()?;
            let stamp = Stamp {
                device_id: db.device_id().into(),
                now: now.into(),
            };
            let value = f(&tx, &stamp)?;
            tx.commit()?;
            Ok::<_, Error>(value)
        })
        .unwrap()
    }

    fn task(db: &Db, title: &str, due: Option<&str>) -> String {
        db.write(|tx, s| {
            tasks::create(
                tx,
                &TaskInput {
                    title: title.into(),
                    due_date: due.map(Into::into),
                    ..Default::default()
                },
                s,
            )
        })
        .unwrap()
        .id
    }

    #[test]
    fn a_reminder_fires_once_when_due() {
        let db = Db::open_in_memory().unwrap();
        let t = task(&db, "Call the bank", None);
        let r = db
            .write(|tx, s| create(tx, &t, "2026-12-09T15:00:00+05:30", None, s))
            .unwrap();
        assert_eq!(r.fire_at, "2026-12-09T09:30:00.000Z");
        assert_eq!(r.title, "Call the bank");

        let early = at(&db, "2026-12-09T09:00:00.000Z", |tx, s| {
            collect(tx, DAY, 8, s)
        });
        assert!(early.is_empty());
        let now = at(&db, "2026-12-09T09:31:00.000Z", |tx, s| {
            collect(tx, DAY, 8, s)
        });
        assert_eq!(
            now,
            [Notice {
                title: "Reminder".into(),
                body: "Call the bank".into()
            }]
        );
        let again = at(&db, "2026-12-09T09:32:00.000Z", |tx, s| {
            collect(tx, DAY, 8, s)
        });
        assert!(again.is_empty());
        assert!(db.with(|c| for_task(c, &t)).unwrap()[0]
            .delivered_at
            .is_some());
    }

    #[test]
    fn missed_reminders_fire_at_the_next_start_unless_the_task_is_done() {
        let db = Db::open_in_memory().unwrap();
        let a = task(&db, "A", None);
        let b = task(&db, "B", None);
        db.write(|tx, s| create(tx, &a, "2026-12-01T10:00:00Z", None, s))
            .unwrap();
        db.write(|tx, s| create(tx, &b, "2026-12-01T10:00:00Z", None, s))
            .unwrap();
        db.write(|tx, s| tasks::set_status(tx, &b, "done", s))
            .unwrap();
        let notices = at(&db, "2026-12-09T08:00:00.000Z", |tx, s| {
            collect(tx, DAY, 8, s)
        });
        assert_eq!(notices.len(), 1);
        assert_eq!(notices[0].body, "A");
    }

    #[test]
    fn due_tasks_get_one_note_a_day_after_nine() {
        let db = Db::open_in_memory().unwrap();
        task(&db, "Pay rent", Some(DAY));
        task(&db, "File taxes", Some(DAY));
        task(&db, "Tomorrow's thing", Some("2026-12-10"));
        let before = at(&db, "2026-12-09T03:00:00.000Z", |tx, s| {
            collect(tx, DAY, 8, s)
        });
        assert!(before.is_empty());
        let morning = at(&db, "2026-12-09T04:00:00.000Z", |tx, s| {
            collect(tx, DAY, 9, s)
        });
        assert_eq!(
            morning,
            [Notice {
                title: "2 things due today".into(),
                body: "Pay rent, File taxes".into()
            }]
        );
        let later = at(&db, "2026-12-09T08:00:00.000Z", |tx, s| {
            collect(tx, DAY, 13, s)
        });
        assert!(later.is_empty());
    }

    #[test]
    fn turned_off_kinds_stay_quiet_and_do_not_pile_up() {
        let db = Db::open_in_memory().unwrap();
        let t = task(&db, "Due thing", Some(DAY));
        db.write(|tx, s| create(tx, &t, "2026-12-09T01:00:00Z", None, s))
            .unwrap();
        db.with(|c| {
            settings::set_preferences(
                c,
                &Preferences {
                    notify_reminders: false,
                    notify_due: false,
                    ..Default::default()
                },
                "2026-12-09T00:00:00Z",
            )
        })
        .unwrap();
        let quiet = at(&db, "2026-12-09T05:00:00.000Z", |tx, s| {
            collect(tx, DAY, 10, s)
        });
        assert!(quiet.is_empty());
        db.with(|c| settings::set_preferences(c, &Preferences::default(), "x"))
            .unwrap();
        let after = at(&db, "2026-12-09T06:00:00.000Z", |tx, s| {
            collect(tx, DAY, 11, s)
        });
        assert!(after.is_empty());
    }

    #[test]
    fn deleted_reminders_never_fire() {
        let db = Db::open_in_memory().unwrap();
        let t = task(&db, "X", None);
        let r = db
            .write(|tx, s| create(tx, &t, "2026-12-09T01:00:00Z", None, s))
            .unwrap();
        db.write(|tx, s| delete(tx, &r.id, s)).unwrap();
        assert!(at(&db, "2026-12-09T05:00:00.000Z", |tx, s| collect(
            tx, DAY, 8, s
        ))
        .is_empty());
        assert!(db.write(|tx, s| create(tx, &t, "soon", None, s)).is_err());
    }

    #[test]
    fn pending_lists_waiting_reminders_until_marked_delivered() {
        let db = Db::open_in_memory().unwrap();
        let t = task(&db, "Call", None);
        let done = task(&db, "Done", None);
        let a = db
            .write(|tx, s| create(tx, &t, "2026-12-09T03:00:00Z", None, s))
            .unwrap();
        let b = db
            .write(|tx, s| create(tx, &t, "2026-12-09T01:00:00Z", None, s))
            .unwrap();
        db.write(|tx, s| create(tx, &done, "2026-12-09T02:00:00Z", None, s))
            .unwrap();
        db.write(|tx, s| tasks::set_status(tx, &done, "done", s))
            .unwrap();
        let ids = |db: &Db| -> Vec<String> {
            db.with(|c| pending(c))
                .unwrap()
                .into_iter()
                .map(|r| r.id)
                .collect()
        };
        assert_eq!(ids(&db), vec![b.id.clone(), a.id.clone()]);
        db.write(|tx, s| mark_delivered(tx, &[b.id.clone(), "unknown".into()], s))
            .unwrap();
        assert_eq!(ids(&db), vec![a.id.clone()]);
        // Delivered on the phone, so the desktop never shows it again.
        assert!(at(&db, "2026-12-09T02:00:00.000Z", collect_reminders).is_empty());
    }
}
