//! Quick capture and the inbox (FR-01.x). Everything captured lands here first
//! and is sorted later into a task, note or project, or archived.

use rusqlite::{params, Connection, Row, Transaction};
use serde::{Deserialize, Serialize};

use super::notes::{self, NoteInput};
use super::projects::{self, ProjectInput};
use super::tasks::{self, clean, TaskInput};
use super::{new_id, Error, Result, Stamp};

pub const KINDS: &[&str] = &["task", "note", "idea", "question", "reminder"];

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InboxItem {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub body: Option<String>,
    pub origin_device_id: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Capture {
    pub kind: String,
    pub title: String,
    #[serde(default)]
    pub body: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Task,
    Note,
    Project,
    Archive,
}

/// What an inbox item became.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Processed {
    pub target: Target,
    /// The new task, note or project; `None` when archived.
    pub id: Option<String>,
}

const COLUMNS: &str = "id, kind, title, body, origin_device_id, created_at";

fn from_row(row: &Row) -> rusqlite::Result<InboxItem> {
    Ok(InboxItem {
        id: row.get(0)?,
        kind: row.get(1)?,
        title: row.get(2)?,
        body: row.get(3)?,
        origin_device_id: row.get(4)?,
        created_at: row.get(5)?,
    })
}

fn get_unprocessed(conn: &Connection, id: &str) -> Result<InboxItem> {
    Ok(conn.query_row(
        &format!(
            "SELECT {COLUMNS} FROM inbox_items
             WHERE id = ?1 AND deleted_at IS NULL AND processed_at IS NULL"
        ),
        [id],
        from_row,
    )?)
}

/// Saves a capture. Only the title is required (FR-01.3).
pub fn capture(tx: &Transaction, capture: &Capture, stamp: &Stamp) -> Result<InboxItem> {
    if !KINDS.contains(&capture.kind.as_str()) {
        return Err(Error::Invalid(format!(
            "Unknown capture type: {}",
            capture.kind
        )));
    }
    let title = capture.title.trim();
    if title.is_empty() {
        return Err(Error::Invalid("Write something to capture".into()));
    }
    let id = new_id();
    tx.execute(
        "INSERT INTO inbox_items (id, kind, title, body, origin_device_id, created_at, updated_at, device_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6, ?5)",
        params![id, capture.kind, title, clean(&capture.body), stamp.device_id, stamp.now],
    )?;
    get_unprocessed(tx, &id)
}

/// Unsorted items, oldest first, so nothing sinks out of sight.
pub fn list(conn: &Connection) -> Result<Vec<InboxItem>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM inbox_items
         WHERE deleted_at IS NULL AND processed_at IS NULL ORDER BY created_at, rowid"
    ))?;
    let rows = stmt.query_map([], from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Turns an item into a task, note or project, or archives it (FR-01.5).
pub fn process(tx: &Transaction, id: &str, target: Target, stamp: &Stamp) -> Result<Processed> {
    let item = get_unprocessed(tx, id)?;
    let new_id = match target {
        Target::Task => Some(
            tasks::create(
                tx,
                &TaskInput {
                    title: item.title.clone(),
                    description: item.body.clone(),
                    ..Default::default()
                },
                stamp,
            )?
            .id,
        ),
        Target::Note => Some(
            notes::create(
                tx,
                &NoteInput {
                    title: item.title.clone(),
                    body: item.body.clone().unwrap_or_default(),
                },
                stamp,
            )?
            .id,
        ),
        Target::Project => Some(
            projects::create(
                tx,
                &ProjectInput {
                    name: item.title.clone(),
                    description: item.body.clone(),
                    area_id: None,
                },
                stamp,
            )?
            .id,
        ),
        Target::Archive => None,
    };
    let target_name = serde_json::to_value(target)
        .ok()
        .and_then(|v| v.as_str().map(String::from));
    tx.execute(
        "UPDATE inbox_items SET processed_at = ?2, processed_into_type = ?3, processed_into_id = ?4,
             updated_at = ?2, device_id = ?5, version = version + 1
         WHERE id = ?1",
        params![id, stamp.now, target_name, new_id, stamp.device_id],
    )?;
    Ok(Processed { target, id: new_id })
}

/// Puts an archived item back in the inbox (undo).
pub fn unarchive(tx: &Transaction, id: &str, stamp: &Stamp) -> Result<InboxItem> {
    let changed = tx.execute(
        "UPDATE inbox_items SET processed_at = NULL, processed_into_type = NULL,
             processed_into_id = NULL, updated_at = ?2, device_id = ?3, version = version + 1
         WHERE id = ?1 AND processed_into_type = 'archive' AND deleted_at IS NULL",
        params![id, stamp.now, stamp.device_id],
    )?;
    if changed == 0 {
        return Err(Error::NotFound);
    }
    get_unprocessed(tx, id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn cap(kind: &str, title: &str, body: Option<&str>) -> Capture {
        Capture {
            kind: kind.into(),
            title: title.into(),
            body: body.map(String::from),
        }
    }

    #[test]
    fn captures_keep_time_and_device_and_list_oldest_first() {
        let db = Db::open_in_memory().unwrap();
        db.write(|tx, s| {
            capture(tx, &cap("idea", "first", None), s)?;
            capture(tx, &cap("task", "second", Some("details")), s)
        })
        .unwrap();
        let items = db.with(|c| list(c)).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].title, "first");
        assert_eq!(items[1].body.as_deref(), Some("details"));
        assert_eq!(items[0].origin_device_id, db.device_id());
        assert!(!items[0].created_at.is_empty());
    }

    #[test]
    fn rejects_empty_and_unknown_captures() {
        let db = Db::open_in_memory().unwrap();
        assert!(db
            .write(|tx, s| capture(tx, &cap("task", "  ", None), s))
            .is_err());
        assert!(db
            .write(|tx, s| capture(tx, &cap("chore", "x", None), s))
            .is_err());
    }

    #[test]
    fn processing_creates_the_target_and_leaves_the_inbox() {
        let db = Db::open_in_memory().unwrap();
        let ids = db
            .write(|tx, s| {
                let mut out = Vec::new();
                for target in [Target::Task, Target::Note, Target::Project] {
                    let item = capture(tx, &cap("idea", "thing", Some("more")), s)?;
                    out.push(process(tx, &item.id, target, s)?.id.unwrap());
                }
                Ok(out)
            })
            .unwrap();
        assert!(db.with(|c| list(c)).unwrap().is_empty());

        let task = db.with(|c| tasks::get(c, &ids[0])).unwrap();
        assert_eq!(task.description.as_deref(), Some("more"));
        let note = db.with(|c| notes::get(c, &ids[1])).unwrap();
        assert_eq!(note.body, "more");
        assert_eq!(
            db.with(|c| projects::get(c, &ids[2])).unwrap().name,
            "thing"
        );
    }

    #[test]
    fn archived_items_can_be_put_back() {
        let db = Db::open_in_memory().unwrap();
        let item = db
            .write(|tx, s| capture(tx, &cap("question", "why?", None), s))
            .unwrap();
        db.write(|tx, s| process(tx, &item.id, Target::Archive, s))
            .unwrap();
        assert!(db.with(|c| list(c)).unwrap().is_empty());
        // An item can't be processed twice.
        assert!(db
            .write(|tx, s| process(tx, &item.id, Target::Task, s))
            .is_err());

        db.write(|tx, s| unarchive(tx, &item.id, s)).unwrap();
        assert_eq!(db.with(|c| list(c)).unwrap().len(), 1);
    }
}
