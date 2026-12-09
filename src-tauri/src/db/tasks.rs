//! Tasks, their views (Today, Upcoming, Backlog, …) and their history.

use rusqlite::{params, Connection, OptionalExtension, Row, Transaction};
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::{new_id, Error, Result, Stamp};

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub status: String,
    pub priority: Option<String>,
    pub project_id: Option<String>,
    pub next_action: Option<String>,
    pub estimated_minutes: Option<i64>,
    pub energy_level: Option<String>,
    pub interest_level: Option<i64>,
    pub due_date: Option<String>,
    pub deferred_until: Option<String>,
    pub completed_at: Option<String>,
    pub archived_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// The fields a user edits directly. Only `title` is required (FR-02.5).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskInput {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub priority: Option<String>,
    #[serde(default)]
    pub project_id: Option<String>,
    #[serde(default)]
    pub next_action: Option<String>,
    #[serde(default)]
    pub estimated_minutes: Option<i64>,
    #[serde(default)]
    pub energy_level: Option<String>,
    #[serde(default)]
    pub interest_level: Option<i64>,
    #[serde(default)]
    pub due_date: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskEvent {
    pub kind: String,
    pub payload: serde_json::Value,
    pub at: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    /// Doing, due today or earlier, or deferred until today or earlier.
    Today,
    /// Due or deferred to a later day.
    Upcoming,
    /// Everything else that's open.
    Backlog,
    /// Completed, newest first.
    Done,
    Archived,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
    pub inbox: i64,
    pub today: i64,
}

pub const STATUSES: &[&str] = &["todo", "doing", "waiting", "done"];
const LEVELS: &[&str] = &["low", "medium", "high"];

const COLUMNS: &str = "id, title, description, status, priority, project_id, next_action,
    estimated_minutes, energy_level, interest_level, due_date, deferred_until,
    completed_at, archived_at, created_at, updated_at";

/// Open, not archived, not deleted.
const OPEN: &str = "deleted_at IS NULL AND archived_at IS NULL AND status != 'done'";
/// `?1` is today's local date. Includes the day's chosen priorities.
const IS_TODAY: &str = "(status = 'doing' OR due_date <= ?1 OR deferred_until <= ?1
    OR id IN (SELECT i.task_id FROM daily_plan_items i JOIN daily_plans p ON p.id = i.plan_id
        WHERE p.local_date = ?1 AND i.deleted_at IS NULL AND p.deleted_at IS NULL))";
const IS_UPCOMING: &str = "(due_date > ?1 OR deferred_until > ?1)";
const PRIORITY_ORDER: &str =
    "CASE priority WHEN 'high' THEN 0 WHEN 'medium' THEN 1 WHEN 'low' THEN 2 ELSE 1 END";

fn from_row(row: &Row) -> rusqlite::Result<Task> {
    Ok(Task {
        id: row.get(0)?,
        title: row.get(1)?,
        description: row.get(2)?,
        status: row.get(3)?,
        priority: row.get(4)?,
        project_id: row.get(5)?,
        next_action: row.get(6)?,
        estimated_minutes: row.get(7)?,
        energy_level: row.get(8)?,
        interest_level: row.get(9)?,
        due_date: row.get(10)?,
        deferred_until: row.get(11)?,
        completed_at: row.get(12)?,
        archived_at: row.get(13)?,
        created_at: row.get(14)?,
        updated_at: row.get(15)?,
    })
}

/// Trims text, turning blank into `None`.
pub fn clean(value: &Option<String>) -> Option<String> {
    value
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(String::from)
}

/// Checks a `YYYY-MM-DD` local date.
pub fn valid_date(date: &Option<String>, field: &str) -> Result<()> {
    match date {
        Some(d) if chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").is_err() => Err(
            Error::Invalid(format!("{field} must be a date like 2026-12-31")),
        ),
        _ => Ok(()),
    }
}

fn validate(input: &TaskInput) -> Result<TaskInput> {
    let title = input.title.trim().to_string();
    if title.is_empty() {
        return Err(Error::Invalid("A task needs a title".into()));
    }
    for (value, field) in [
        (&input.priority, "Priority"),
        (&input.energy_level, "Energy"),
    ] {
        if let Some(v) = value {
            if !LEVELS.contains(&v.as_str()) {
                return Err(Error::Invalid(format!(
                    "{field} must be low, medium or high"
                )));
            }
        }
    }
    if input.estimated_minutes.is_some_and(|m| m <= 0) {
        return Err(Error::Invalid(
            "The estimate must be at least 1 minute".into(),
        ));
    }
    if input.interest_level.is_some_and(|i| !(1..=5).contains(&i)) {
        return Err(Error::Invalid("Interest must be between 1 and 5".into()));
    }
    let due_date = clean(&input.due_date);
    valid_date(&due_date, "The due date")?;
    Ok(TaskInput {
        title,
        description: clean(&input.description),
        next_action: clean(&input.next_action),
        project_id: clean(&input.project_id),
        due_date,
        ..input.clone()
    })
}

pub(crate) fn log_event(
    tx: &Transaction,
    task_id: &str,
    kind: &str,
    payload: serde_json::Value,
    stamp: &Stamp,
) -> Result<()> {
    tx.execute(
        "INSERT INTO task_events (id, task_id, kind, payload_json, at, device_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            new_id(),
            task_id,
            kind,
            payload.to_string(),
            stamp.now,
            stamp.device_id
        ],
    )?;
    Ok(())
}

pub fn get(conn: &Connection, id: &str) -> Result<Task> {
    Ok(conn.query_row(
        &format!("SELECT {COLUMNS} FROM tasks WHERE id = ?1 AND deleted_at IS NULL"),
        [id],
        from_row,
    )?)
}

pub fn create(tx: &Transaction, input: &TaskInput, stamp: &Stamp) -> Result<Task> {
    let input = validate(input)?;
    let id = new_id();
    tx.execute(
        "INSERT INTO tasks (id, title, description, priority, project_id, next_action,
             estimated_minutes, energy_level, interest_level, due_date,
             origin_device_id, created_at, updated_at, device_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12, ?11)",
        params![
            id,
            input.title,
            input.description,
            input.priority,
            input.project_id,
            input.next_action,
            input.estimated_minutes,
            input.energy_level,
            input.interest_level,
            input.due_date,
            stamp.device_id,
            stamp.now
        ],
    )?;
    log_event(tx, &id, "created", json!({ "title": input.title }), stamp)?;
    get(tx, &id)
}

/// Saves the editable fields, recording which ones changed.
pub fn update(tx: &Transaction, id: &str, input: &TaskInput, stamp: &Stamp) -> Result<Task> {
    let input = validate(input)?;
    let old = get(tx, id)?;
    let mut changed = Vec::new();
    macro_rules! diff {
        ($field:ident, $name:literal) => {
            if old.$field != input.$field {
                changed.push($name);
            }
        };
    }
    if old.title != input.title {
        changed.push("title");
    }
    diff!(description, "description");
    diff!(priority, "priority");
    diff!(project_id, "project");
    diff!(next_action, "nextAction");
    diff!(estimated_minutes, "estimate");
    diff!(energy_level, "energy");
    diff!(interest_level, "interest");
    diff!(due_date, "dueDate");
    if changed.is_empty() {
        return Ok(old);
    }
    tx.execute(
        "UPDATE tasks SET title = ?2, description = ?3, priority = ?4, project_id = ?5,
             next_action = ?6, estimated_minutes = ?7, energy_level = ?8, interest_level = ?9,
             due_date = ?10, updated_at = ?11, device_id = ?12, version = version + 1
         WHERE id = ?1",
        params![
            id,
            input.title,
            input.description,
            input.priority,
            input.project_id,
            input.next_action,
            input.estimated_minutes,
            input.energy_level,
            input.interest_level,
            input.due_date,
            stamp.now,
            stamp.device_id
        ],
    )?;
    // Keep the old next action in the history, so it is never lost.
    let mut payload = json!({ "fields": changed });
    if changed.contains(&"nextAction") {
        payload["previousNextAction"] = json!(old.next_action);
    }
    log_event(tx, id, "edited", payload, stamp)?;
    get(tx, id)
}

pub fn set_status(tx: &Transaction, id: &str, status: &str, stamp: &Stamp) -> Result<Task> {
    if !STATUSES.contains(&status) {
        return Err(Error::Invalid(format!("Unknown status: {status}")));
    }
    let old = get(tx, id)?;
    if old.status == status {
        return Ok(old);
    }
    let completed_at = (status == "done").then_some(stamp.now.as_str());
    tx.execute(
        "UPDATE tasks SET status = ?2, completed_at = ?3, updated_at = ?4, device_id = ?5,
             version = version + 1
         WHERE id = ?1",
        params![id, status, completed_at, stamp.now, stamp.device_id],
    )?;
    log_event(
        tx,
        id,
        "status",
        json!({ "from": old.status, "to": status }),
        stamp,
    )?;
    get(tx, id)
}

/// Sets the next action from a saved session context, keeping the old one in
/// the history. Blank leaves it unchanged.
pub fn set_next_action(
    tx: &Transaction,
    id: &str,
    next_action: &Option<String>,
    stamp: &Stamp,
) -> Result<Task> {
    let old = get(tx, id)?;
    let next_action = clean(next_action);
    if next_action.is_none() || next_action == old.next_action {
        return Ok(old);
    }
    tx.execute(
        "UPDATE tasks SET next_action = ?2, updated_at = ?3, device_id = ?4,
             version = version + 1
         WHERE id = ?1",
        params![id, next_action, stamp.now, stamp.device_id],
    )?;
    log_event(
        tx,
        id,
        "edited",
        json!({ "fields": ["nextAction"], "previousNextAction": old.next_action }),
        stamp,
    )?;
    get(tx, id)
}

/// Hides the task from Today and Backlog until `until` (a local date), or
/// brings it back with `None`.
pub fn defer(tx: &Transaction, id: &str, until: Option<String>, stamp: &Stamp) -> Result<Task> {
    let until = clean(&until);
    valid_date(&until, "The defer date")?;
    let old = get(tx, id)?;
    tx.execute(
        "UPDATE tasks SET deferred_until = ?2, updated_at = ?3, device_id = ?4,
             version = version + 1
         WHERE id = ?1",
        params![id, until, stamp.now, stamp.device_id],
    )?;
    log_event(
        tx,
        id,
        "deferred",
        json!({ "from": old.deferred_until, "to": until }),
        stamp,
    )?;
    get(tx, id)
}

pub fn set_archived(tx: &Transaction, id: &str, archived: bool, stamp: &Stamp) -> Result<Task> {
    let old = get(tx, id)?;
    if old.archived_at.is_some() == archived {
        return Ok(old);
    }
    let archived_at = archived.then_some(stamp.now.as_str());
    tx.execute(
        "UPDATE tasks SET archived_at = ?2, updated_at = ?3, device_id = ?4,
             version = version + 1
         WHERE id = ?1",
        params![id, archived_at, stamp.now, stamp.device_id],
    )?;
    let kind = if archived { "archived" } else { "unarchived" };
    log_event(tx, id, kind, json!({}), stamp)?;
    get(tx, id)
}

/// Tombstones the task. `restore` undoes it.
pub fn delete(tx: &Transaction, id: &str, stamp: &Stamp) -> Result<()> {
    get(tx, id)?;
    tx.execute(
        "UPDATE tasks SET deleted_at = ?2, updated_at = ?2, device_id = ?3, version = version + 1
         WHERE id = ?1",
        params![id, stamp.now, stamp.device_id],
    )?;
    log_event(tx, id, "deleted", json!({}), stamp)
}

pub fn restore(tx: &Transaction, id: &str, stamp: &Stamp) -> Result<Task> {
    let changed = tx.execute(
        "UPDATE tasks SET deleted_at = NULL, updated_at = ?2, device_id = ?3,
             version = version + 1
         WHERE id = ?1 AND deleted_at IS NOT NULL",
        params![id, stamp.now, stamp.device_id],
    )?;
    if changed == 0 {
        return Err(Error::NotFound);
    }
    log_event(tx, id, "restored", json!({}), stamp)?;
    get(tx, id)
}

/// Tasks in a view. `today` is the user's local date, `YYYY-MM-DD`.
pub fn list(conn: &Connection, view: View, today: &str) -> Result<Vec<Task>> {
    let sql = match view {
        View::Today => format!(
            "SELECT {COLUMNS} FROM tasks WHERE {OPEN} AND {IS_TODAY}
             ORDER BY status != 'doing', coalesce(due_date, '9999'), {PRIORITY_ORDER}, created_at"
        ),
        View::Upcoming => format!(
            "SELECT {COLUMNS} FROM tasks WHERE {OPEN} AND NOT coalesce({IS_TODAY}, 0)
                 AND coalesce({IS_UPCOMING}, 0)
             ORDER BY min(coalesce(due_date, '9999'), coalesce(deferred_until, '9999')),
                 {PRIORITY_ORDER}, created_at"
        ),
        View::Backlog => format!(
            "SELECT {COLUMNS} FROM tasks WHERE {OPEN} AND NOT coalesce({IS_TODAY}, 0)
                 AND NOT coalesce({IS_UPCOMING}, 0)
             ORDER BY {PRIORITY_ORDER}, created_at DESC"
        ),
        View::Done => format!(
            "SELECT {COLUMNS} FROM tasks
             WHERE deleted_at IS NULL AND archived_at IS NULL AND status = 'done'
                 AND ?1 = ?1
             ORDER BY completed_at DESC LIMIT 200"
        ),
        View::Archived => format!(
            "SELECT {COLUMNS} FROM tasks
             WHERE deleted_at IS NULL AND archived_at IS NOT NULL AND ?1 = ?1
             ORDER BY archived_at DESC LIMIT 200"
        ),
    };
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([today], from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// A project's tasks that aren't archived: open ones first, then done.
pub fn list_for_project(conn: &Connection, project_id: &str) -> Result<Vec<Task>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM tasks
         WHERE project_id = ?1 AND deleted_at IS NULL AND archived_at IS NULL
         ORDER BY status = 'done', {PRIORITY_ORDER}, coalesce(due_date, '9999'), created_at"
    ))?;
    let rows = stmt.query_map([project_id], from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn events(conn: &Connection, task_id: &str) -> Result<Vec<TaskEvent>> {
    let mut stmt = conn.prepare(
        "SELECT kind, payload_json, at FROM task_events WHERE task_id = ?1 ORDER BY at, rowid",
    )?;
    let rows = stmt.query_map([task_id], |row| {
        let payload: String = row.get(1)?;
        Ok(TaskEvent {
            kind: row.get(0)?,
            payload: serde_json::from_str(&payload).unwrap_or_default(),
            at: row.get(2)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn counts(conn: &Connection, today: &str) -> Result<Counts> {
    let today_count = conn.query_row(
        &format!("SELECT count(*) FROM tasks WHERE {OPEN} AND {IS_TODAY}"),
        [today],
        |r| r.get(0),
    )?;
    let inbox = conn.query_row(
        "SELECT count(*) FROM inbox_items WHERE deleted_at IS NULL AND processed_at IS NULL",
        [],
        |r| r.get(0),
    )?;
    Ok(Counts {
        inbox,
        today: today_count,
    })
}

/// The title of a live task, if it exists.
pub fn title(conn: &Connection, id: &str) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT title FROM tasks WHERE id = ?1 AND deleted_at IS NULL",
            [id],
            |r| r.get(0),
        )
        .optional()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    pub fn task(title: &str) -> TaskInput {
        TaskInput {
            title: title.into(),
            ..Default::default()
        }
    }

    fn ids(tasks: &[Task]) -> Vec<&str> {
        tasks.iter().map(|t| t.title.as_str()).collect()
    }

    #[test]
    fn create_needs_only_a_title_and_trims_blanks() {
        let db = Db::open_in_memory().unwrap();
        let t = db
            .write(|tx, s| {
                create(
                    tx,
                    &TaskInput {
                        title: "  Fix the build ".into(),
                        next_action: Some("   ".into()),
                        ..Default::default()
                    },
                    s,
                )
            })
            .unwrap();
        assert_eq!(t.title, "Fix the build");
        assert_eq!(t.next_action, None);
        assert_eq!(t.status, "todo");
        assert!(db.write(|tx, s| create(tx, &task("  "), s)).is_err());
    }

    #[test]
    fn rejects_bad_fields_with_readable_messages() {
        let db = Db::open_in_memory().unwrap();
        let bad = [
            TaskInput {
                priority: Some("urgent".into()),
                ..task("a")
            },
            TaskInput {
                due_date: Some("tomorrow".into()),
                ..task("a")
            },
            TaskInput {
                interest_level: Some(9),
                ..task("a")
            },
        ];
        for input in bad {
            let err = db.write(|tx, s| create(tx, &input, s)).unwrap_err();
            assert!(!err.contains("Database error"), "{err}");
        }
    }

    #[test]
    fn views_split_open_tasks_without_overlap() {
        let db = Db::open_in_memory().unwrap();
        let today = "2026-12-09";
        db.write(|tx, s| {
            create(
                tx,
                &TaskInput {
                    due_date: Some("2026-12-01".into()),
                    ..task("overdue")
                },
                s,
            )?;
            create(
                tx,
                &TaskInput {
                    due_date: Some(today.into()),
                    ..task("due today")
                },
                s,
            )?;
            create(
                tx,
                &TaskInput {
                    due_date: Some("2026-12-20".into()),
                    ..task("later")
                },
                s,
            )?;
            let doing = create(tx, &task("in progress"), s)?;
            set_status(tx, &doing.id, "doing", s)?;
            create(tx, &task("someday"), s)?;
            let deferred = create(tx, &task("deferred"), s)?;
            defer(tx, &deferred.id, Some("2026-12-15".into()), s)?;
            let done = create(tx, &task("finished"), s)?;
            set_status(tx, &done.id, "done", s)?;
            Ok(())
        })
        .unwrap();

        let view = |v| db.with(|c| list(c, v, today)).unwrap();
        assert_eq!(
            ids(&view(View::Today)),
            ["in progress", "overdue", "due today"]
        );
        assert_eq!(ids(&view(View::Upcoming)), ["deferred", "later"]);
        assert_eq!(ids(&view(View::Backlog)), ["someday"]);
        assert_eq!(ids(&view(View::Done)), ["finished"]);
        assert_eq!(
            db.with(|c| counts(c, today)).unwrap(),
            Counts { inbox: 0, today: 3 }
        );
    }

    #[test]
    fn deferred_task_comes_back_on_its_day() {
        let db = Db::open_in_memory().unwrap();
        db.write(|tx, s| {
            let t = create(tx, &task("later"), s)?;
            defer(tx, &t.id, Some("2026-12-10".into()), s)
        })
        .unwrap();
        let today = |d| db.with(|c| list(c, View::Today, d)).unwrap().len();
        assert_eq!(today("2026-12-09"), 0);
        assert_eq!(today("2026-12-10"), 1);
    }

    #[test]
    fn completing_keeps_the_task_and_its_history() {
        let db = Db::open_in_memory().unwrap();
        let t = db
            .write(|tx, s| create(tx, &task("write tests"), s))
            .unwrap();
        let done = db.write(|tx, s| set_status(tx, &t.id, "done", s)).unwrap();
        assert!(done.completed_at.is_some());
        let reopened = db.write(|tx, s| set_status(tx, &t.id, "todo", s)).unwrap();
        assert_eq!(reopened.completed_at, None);

        let kinds: Vec<String> = db
            .with(|c| events(c, &t.id))
            .unwrap()
            .into_iter()
            .map(|e| e.kind)
            .collect();
        assert_eq!(kinds, ["created", "status", "status"]);
    }

    #[test]
    fn editing_records_changed_fields_and_the_old_next_action() {
        let db = Db::open_in_memory().unwrap();
        let t = db
            .write(|tx, s| {
                create(
                    tx,
                    &TaskInput {
                        next_action: Some("read the logs".into()),
                        ..task("debug")
                    },
                    s,
                )
            })
            .unwrap();
        let input = TaskInput {
            next_action: Some("add a failing test".into()),
            ..task("debug")
        };
        db.write(|tx, s| update(tx, &t.id, &input, s)).unwrap();
        // Saving the same values again records nothing.
        db.write(|tx, s| update(tx, &t.id, &input, s)).unwrap();

        let events = db.with(|c| events(c, &t.id)).unwrap();
        assert_eq!(events.len(), 2);
        assert_eq!(events[1].payload["fields"], json!(["nextAction"]));
        assert_eq!(events[1].payload["previousNextAction"], "read the logs");
    }

    #[test]
    fn archived_and_deleted_tasks_leave_the_views_and_can_come_back() {
        let db = Db::open_in_memory().unwrap();
        let today = "2026-12-09";
        let (a, b) = db
            .write(|tx, s| Ok((create(tx, &task("a"), s)?, create(tx, &task("b"), s)?)))
            .unwrap();
        db.write(|tx, s| {
            set_archived(tx, &a.id, true, s)?;
            delete(tx, &b.id, s)
        })
        .unwrap();
        let backlog = || db.with(|c| list(c, View::Backlog, today)).unwrap().len();
        assert_eq!(backlog(), 0);
        assert_eq!(
            db.with(|c| list(c, View::Archived, today)).unwrap().len(),
            1
        );
        assert!(db.with(|c| get(c, &b.id)).is_err());

        db.write(|tx, s| {
            set_archived(tx, &a.id, false, s)?;
            restore(tx, &b.id, s)
        })
        .unwrap();
        assert_eq!(backlog(), 2);
    }

    #[test]
    fn every_change_is_in_the_change_log() {
        let db = Db::open_in_memory().unwrap();
        let t = db.write(|tx, s| create(tx, &task("a"), s)).unwrap();
        db.write(|tx, s| delete(tx, &t.id, s)).unwrap();
        let ops: Vec<String> = db
            .with(|c| {
                let mut stmt = c.prepare(
                    "SELECT op FROM change_log WHERE entity = 'task' AND entity_id = ?1 ORDER BY seq",
                )?;
                let rows = stmt.query_map([&t.id], |r| r.get(0))?;
                rows.collect::<rusqlite::Result<Vec<String>>>()
            })
            .unwrap();
        assert_eq!(ops, ["insert", "delete"]);
    }
}
