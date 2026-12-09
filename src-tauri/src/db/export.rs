//! Export (FR-07.6): everything as JSON, plus notes and journal entries as
//! Markdown files any editor can open.

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::types::ValueRef;
use rusqlite::Connection;
use serde_json::{json, Map, Value};

use super::notes;
use super::{Error, Result};

/// Tables in the JSON export, with the key each appears under.
const TABLES: &[(&str, &str)] = &[
    ("areas", "areas"),
    ("projects", "projects"),
    ("inbox_items", "inboxItems"),
    ("tasks", "tasks"),
    ("task_events", "taskEvents"),
    ("notes", "notes"),
    ("links", "links"),
    ("focus_sessions", "focusSessions"),
    ("session_contexts", "sessionContexts"),
    ("distractions", "distractions"),
    ("daily_plans", "dailyPlans"),
    ("daily_plan_items", "dailyPlanItems"),
    ("reminders", "reminders"),
    ("blocked_websites", "blockedWebsites"),
];

fn io(e: std::io::Error) -> Error {
    Error::Invalid(format!("Couldn't write the export: {e}"))
}

/// Every live row of `table`, column names as keys.
fn rows(conn: &Connection, table: &str) -> Result<Vec<Value>> {
    let has_tombstones = table != "task_events";
    let sql = if has_tombstones {
        format!("SELECT * FROM {table} WHERE deleted_at IS NULL ORDER BY rowid")
    } else {
        format!("SELECT * FROM {table} ORDER BY rowid")
    };
    let mut stmt = conn.prepare(&sql)?;
    let names: Vec<String> = stmt.column_names().map(String::from).collect();
    let mut rows = stmt.query([])?;
    let mut out = Vec::new();
    while let Some(row) = rows.next()? {
        let mut object = Map::new();
        for (i, name) in names.iter().enumerate() {
            let value = match row.get_ref(i)? {
                ValueRef::Null => Value::Null,
                ValueRef::Integer(n) => json!(n),
                ValueRef::Real(f) => json!(f),
                ValueRef::Text(t) => json!(String::from_utf8_lossy(t)),
                ValueRef::Blob(b) => json!(b),
            };
            object.insert(name.clone(), value);
        }
        out.push(Value::Object(object));
    }
    Ok(out)
}

/// A file name from a title: lowercase words joined by dashes.
fn slug(title: &str) -> String {
    let words: Vec<String> = title
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect();
    let slug = words.join("-");
    let slug: String = slug.chars().take(60).collect();
    if slug.is_empty() {
        "untitled".into()
    } else {
        slug
    }
}

/// Writes `chitta-export-<time>/` inside `dir` and returns its path.
pub fn export(conn: &Connection, dir: &Path, now: &str) -> Result<PathBuf> {
    let stamp: String = now
        .chars()
        .take(19)
        .map(|c| if c == ':' { '-' } else { c })
        .collect();
    let root = dir.join(format!("chitta-export-{stamp}"));
    fs::create_dir_all(root.join("notes")).map_err(io)?;
    fs::create_dir_all(root.join("journal")).map_err(io)?;

    let schema_version: i64 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
    let mut data = Map::new();
    data.insert("exportedAt".into(), json!(now));
    data.insert("schemaVersion".into(), json!(schema_version));
    for (table, key) in TABLES {
        data.insert((*key).into(), Value::Array(rows(conn, table)?));
    }
    let json = serde_json::to_string_pretty(&Value::Object(data))
        .map_err(|e| Error::Invalid(e.to_string()))?;
    fs::write(root.join("data.json"), json).map_err(io)?;

    for note in notes::list(conn)? {
        // The ID suffix keeps two notes with the same title apart.
        let name = format!("{}-{}.md", slug(&note.title), &note.id[note.id.len() - 6..]);
        let heading = if note.title.is_empty() {
            "Untitled"
        } else {
            &note.title
        };
        fs::write(
            root.join("notes").join(name),
            format!("# {heading}\n\n{}\n", note.body),
        )
        .map_err(io)?;
    }
    for entry in notes::list_journal(conn, i64::MAX)? {
        let date = entry.journal_date.unwrap_or_default();
        fs::write(
            root.join("journal").join(format!("{date}.md")),
            format!("# {date}\n\n{}\n", entry.body),
        )
        .map_err(io)?;
    }
    Ok(root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::notes::NoteInput;
    use crate::db::tasks::{self, TaskInput};
    use crate::db::Db;

    #[test]
    fn slugs_are_safe_file_names() {
        assert_eq!(slug("Design: v2 / API?"), "design-v2-api");
        assert_eq!(slug("  "), "untitled");
    }

    #[test]
    fn writes_json_and_markdown_without_deleted_rows() {
        let db = Db::open_in_memory().unwrap();
        db.write(|tx, s| {
            notes::create(
                tx,
                &NoteInput {
                    title: "Ideas".into(),
                    body: "- one\n- two".into(),
                },
                s,
            )?;
            notes::save_journal(tx, "2026-12-09", "Good day", s)?;
            tasks::create(
                tx,
                &TaskInput {
                    title: "keep".into(),
                    ..Default::default()
                },
                s,
            )?;
            let gone = tasks::create(
                tx,
                &TaskInput {
                    title: "gone".into(),
                    ..Default::default()
                },
                s,
            )?;
            tasks::delete(tx, &gone.id, s)
        })
        .unwrap();

        let dir = std::env::temp_dir().join(format!("chitta-export-test-{}", crate::db::new_id()));
        let root = db
            .with(|c| export(c, &dir, "2026-12-09T10:00:00.000Z"))
            .unwrap();
        assert!(root.ends_with("chitta-export-2026-12-09T10-00-00"));

        let data: Value =
            serde_json::from_str(&fs::read_to_string(root.join("data.json")).unwrap()).unwrap();
        let titles: Vec<&str> = data["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["title"].as_str().unwrap())
            .collect();
        assert_eq!(titles, ["keep"]);
        assert_eq!(data["schemaVersion"], crate::db::MIGRATIONS.len());

        let note_file = fs::read_dir(root.join("notes"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap();
        assert!(note_file
            .file_name()
            .to_string_lossy()
            .starts_with("ideas-"));
        assert_eq!(
            fs::read_to_string(note_file.path()).unwrap(),
            "# Ideas\n\n- one\n- two\n"
        );
        assert_eq!(
            fs::read_to_string(root.join("journal/2026-12-09.md")).unwrap(),
            "# 2026-12-09\n\nGood day\n"
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
