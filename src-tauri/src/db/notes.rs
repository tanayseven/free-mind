//! Markdown notes, the daily journal (FR-07.1–07.3) and links from notes to
//! tasks and projects.

use rusqlite::{params, Connection, OptionalExtension, Row, Transaction};
use serde::{Deserialize, Serialize};

use super::tasks::valid_date;
use super::{new_id, projects, tasks, Error, Result, Stamp};

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub journal_date: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteInput {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub body: String,
}

/// Something a note links to, or a note linking to something.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Linked {
    pub entity: String,
    pub id: String,
    pub title: String,
}

const COLUMNS: &str = "id, kind, title, body_md, journal_date, created_at, updated_at";

fn from_row(row: &Row) -> rusqlite::Result<Note> {
    Ok(Note {
        id: row.get(0)?,
        kind: row.get(1)?,
        title: row.get(2)?,
        body: row.get(3)?,
        journal_date: row.get(4)?,
        created_at: row.get(5)?,
        updated_at: row.get(6)?,
    })
}

pub fn get(conn: &Connection, id: &str) -> Result<Note> {
    Ok(conn.query_row(
        &format!("SELECT {COLUMNS} FROM notes WHERE id = ?1 AND deleted_at IS NULL"),
        [id],
        from_row,
    )?)
}

/// Notes (not journal entries), most recently edited first.
pub fn list(conn: &Connection) -> Result<Vec<Note>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM notes WHERE kind = 'note' AND deleted_at IS NULL
         ORDER BY updated_at DESC"
    ))?;
    let rows = stmt.query_map([], from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// A note may start empty; the title can be filled in later.
pub fn create(tx: &Transaction, input: &NoteInput, stamp: &Stamp) -> Result<Note> {
    let id = new_id();
    tx.execute(
        "INSERT INTO notes (id, kind, title, body_md, origin_device_id, created_at, updated_at, device_id)
         VALUES (?1, 'note', ?2, ?3, ?4, ?5, ?5, ?4)",
        params![id, input.title.trim(), input.body, stamp.device_id, stamp.now],
    )?;
    get(tx, &id)
}

pub fn update(tx: &Transaction, id: &str, input: &NoteInput, stamp: &Stamp) -> Result<Note> {
    let old = get(tx, id)?;
    let title = input.title.trim();
    if old.title == title && old.body == input.body {
        return Ok(old);
    }
    tx.execute(
        "UPDATE notes SET title = ?2, body_md = ?3, updated_at = ?4, device_id = ?5,
             version = version + 1
         WHERE id = ?1",
        params![id, title, input.body, stamp.now, stamp.device_id],
    )?;
    get(tx, id)
}

pub fn delete(tx: &Transaction, id: &str, stamp: &Stamp) -> Result<()> {
    get(tx, id)?;
    tx.execute(
        "UPDATE notes SET deleted_at = ?2, updated_at = ?2, device_id = ?3, version = version + 1
         WHERE id = ?1",
        params![id, stamp.now, stamp.device_id],
    )?;
    Ok(())
}

pub fn restore(tx: &Transaction, id: &str, stamp: &Stamp) -> Result<Note> {
    let changed = tx.execute(
        "UPDATE notes SET deleted_at = NULL, updated_at = ?2, device_id = ?3, version = version + 1
         WHERE id = ?1 AND deleted_at IS NOT NULL",
        params![id, stamp.now, stamp.device_id],
    )?;
    if changed == 0 {
        return Err(Error::NotFound);
    }
    get(tx, id)
}

/// The journal entry for a local date, if one has been written.
pub fn journal(conn: &Connection, date: &str) -> Result<Option<Note>> {
    Ok(conn
        .query_row(
            &format!(
                "SELECT {COLUMNS} FROM notes
                 WHERE kind = 'journal' AND journal_date = ?1 AND deleted_at IS NULL"
            ),
            [date],
            from_row,
        )
        .optional()?)
}

/// Creates or updates the entry for `date`. An empty body on a day with no
/// entry creates nothing.
pub fn save_journal(
    tx: &Transaction,
    date: &str,
    body: &str,
    stamp: &Stamp,
) -> Result<Option<Note>> {
    valid_date(&Some(date.to_string()), "The journal date")?;
    match journal(tx, date)? {
        Some(entry) if entry.body == body => Ok(Some(entry)),
        Some(entry) => {
            tx.execute(
                "UPDATE notes SET body_md = ?2, updated_at = ?3, device_id = ?4,
                     version = version + 1
                 WHERE id = ?1",
                params![entry.id, body, stamp.now, stamp.device_id],
            )?;
            Ok(Some(get(tx, &entry.id)?))
        }
        None if body.trim().is_empty() => Ok(None),
        None => {
            let id = new_id();
            tx.execute(
                "INSERT INTO notes (id, kind, journal_date, body_md, origin_device_id,
                     created_at, updated_at, device_id)
                 VALUES (?1, 'journal', ?2, ?3, ?4, ?5, ?5, ?4)",
                params![id, date, body, stamp.device_id, stamp.now],
            )?;
            Ok(Some(get(tx, &id)?))
        }
    }
}

/// Recent journal entries, newest day first.
pub fn list_journal(conn: &Connection, limit: i64) -> Result<Vec<Note>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM notes WHERE kind = 'journal' AND deleted_at IS NULL
         ORDER BY journal_date DESC LIMIT ?1"
    ))?;
    let rows = stmt.query_map([limit], from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn target_title(conn: &Connection, entity: &str, id: &str) -> Result<Option<String>> {
    match entity {
        "task" => tasks::title(conn, id),
        "project" => Ok(projects::get(conn, id).ok().map(|p| p.name)),
        _ => Err(Error::Invalid(format!("Notes can't link to a {entity}"))),
    }
}

pub fn link(tx: &Transaction, note_id: &str, entity: &str, id: &str, stamp: &Stamp) -> Result<()> {
    get(tx, note_id)?;
    if target_title(tx, entity, id)?.is_none() {
        return Err(Error::NotFound);
    }
    tx.execute(
        "INSERT INTO links (id, from_type, from_id, to_type, to_id, created_at, updated_at, device_id)
         SELECT ?1, 'note', ?2, ?3, ?4, ?5, ?5, ?6
         WHERE NOT EXISTS (SELECT 1 FROM links WHERE from_type = 'note' AND from_id = ?2
             AND to_type = ?3 AND to_id = ?4 AND deleted_at IS NULL)",
        params![new_id(), note_id, entity, id, stamp.now, stamp.device_id],
    )?;
    Ok(())
}

pub fn unlink(
    tx: &Transaction,
    note_id: &str,
    entity: &str,
    id: &str,
    stamp: &Stamp,
) -> Result<()> {
    tx.execute(
        "UPDATE links SET deleted_at = ?4, updated_at = ?4, device_id = ?5, version = version + 1
         WHERE from_type = 'note' AND from_id = ?1 AND to_type = ?2 AND to_id = ?3
             AND deleted_at IS NULL",
        params![note_id, entity, id, stamp.now, stamp.device_id],
    )?;
    Ok(())
}

/// The live tasks and projects a note links to.
pub fn links_from(conn: &Connection, note_id: &str) -> Result<Vec<Linked>> {
    let mut stmt = conn.prepare(
        "SELECT to_type, to_id FROM links
         WHERE from_type = 'note' AND from_id = ?1 AND deleted_at IS NULL ORDER BY created_at",
    )?;
    let pairs = stmt
        .query_map([note_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut out = Vec::new();
    for (entity, id) in pairs {
        if let Some(title) = target_title(conn, &entity, &id)? {
            out.push(Linked { entity, id, title });
        }
    }
    Ok(out)
}

/// The live notes linking to a task or project.
pub fn links_to(conn: &Connection, entity: &str, id: &str) -> Result<Vec<Linked>> {
    let mut stmt = conn.prepare(
        "SELECT n.id, n.title FROM links l JOIN notes n ON n.id = l.from_id
         WHERE l.to_type = ?1 AND l.to_id = ?2 AND l.deleted_at IS NULL AND n.deleted_at IS NULL
         ORDER BY n.updated_at DESC",
    )?;
    let rows = stmt.query_map([entity, id], |r| {
        Ok(Linked {
            entity: "note".into(),
            id: r.get(0)?,
            title: r.get(1)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn note(title: &str, body: &str) -> NoteInput {
        NoteInput {
            title: title.into(),
            body: body.into(),
        }
    }

    #[test]
    fn notes_list_newest_edit_first_and_can_be_restored() {
        let db = Db::open_in_memory().unwrap();
        let (a, _b) = db
            .write(|tx, s| {
                Ok((
                    create(tx, &note("a", ""), s)?,
                    create(tx, &note("b", ""), s)?,
                ))
            })
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
        db.write(|tx, s| update(tx, &a.id, &note("a", "edited"), s))
            .unwrap();
        let titles: Vec<String> = db
            .with(|c| list(c))
            .unwrap()
            .into_iter()
            .map(|n| n.title)
            .collect();
        assert_eq!(titles, ["a", "b"]);

        db.write(|tx, s| delete(tx, &a.id, s)).unwrap();
        assert_eq!(db.with(|c| list(c)).unwrap().len(), 1);
        db.write(|tx, s| restore(tx, &a.id, s)).unwrap();
        assert_eq!(db.with(|c| list(c)).unwrap().len(), 2);
    }

    #[test]
    fn one_journal_entry_per_day() {
        let db = Db::open_in_memory().unwrap();
        let day = "2026-12-09";
        assert_eq!(
            db.write(|tx, s| save_journal(tx, day, "  ", s)).unwrap(),
            None
        );
        let first = db
            .write(|tx, s| save_journal(tx, day, "Morning", s))
            .unwrap()
            .unwrap();
        let second = db
            .write(|tx, s| save_journal(tx, day, "Morning\nEvening", s))
            .unwrap()
            .unwrap();
        assert_eq!(first.id, second.id);
        assert_eq!(db.with(|c| list_journal(c, 10)).unwrap().len(), 1);
        // Journal entries aren't in the notes list.
        assert!(db.with(|c| list(c)).unwrap().is_empty());
        assert!(db
            .write(|tx, s| save_journal(tx, "Monday", "x", s))
            .is_err());
    }

    #[test]
    fn links_work_both_ways_and_skip_deleted_targets() {
        let db = Db::open_in_memory().unwrap();
        let (n, t) = db
            .write(|tx, s| {
                let n = create(tx, &note("design", ""), s)?;
                let t = tasks::create(
                    tx,
                    &tasks::TaskInput {
                        title: "build it".into(),
                        ..Default::default()
                    },
                    s,
                )?;
                link(tx, &n.id, "task", &t.id, s)?;
                link(tx, &n.id, "task", &t.id, s)?; // no duplicate
                Ok((n, t))
            })
            .unwrap();
        assert_eq!(db.with(|c| links_from(c, &n.id)).unwrap().len(), 1);
        assert_eq!(
            db.with(|c| links_to(c, "task", &t.id)).unwrap()[0].title,
            "design"
        );

        db.write(|tx, s| tasks::delete(tx, &t.id, s)).unwrap();
        assert!(db.with(|c| links_from(c, &n.id)).unwrap().is_empty());

        db.write(|tx, s| tasks::restore(tx, &t.id, s).map(|_| ()))
            .unwrap();
        db.write(|tx, s| unlink(tx, &n.id, "task", &t.id, s))
            .unwrap();
        assert!(db.with(|c| links_from(c, &n.id)).unwrap().is_empty());
    }
}
