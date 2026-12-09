//! Offline full-text search (FR-07.4, FR-07.5) over the `search_index` FTS5
//! table, which triggers keep in step with the source tables.

use rusqlite::{Connection, Transaction};
use serde::Serialize;

use super::Result;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hit {
    /// `task`, `project`, `note`, `journal`, `inbox`, or `context` (a task's
    /// saved session context; `id` is the task's), or `plan` (a day's planning
    /// note and reflection; `title` is the date).
    pub entity: String,
    pub id: String,
    /// Matched terms are wrapped in `\u{2}` … `\u{3}`: control characters, so
    /// they can't clash with user text and need no HTML escaping.
    pub title: String,
    pub snippet: String,
}

/// Turns what the user typed into an FTS5 query: every word must match, as a
/// prefix, and FTS5 syntax characters are taken literally.
fn fts_query(input: &str) -> Option<String> {
    let terms: Vec<String> = input
        .split_whitespace()
        .map(|word| format!("\"{}\"*", word.replace('"', "\"\"")))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" "))
}

pub fn search(conn: &Connection, input: &str, limit: i64) -> Result<Vec<Hit>> {
    let Some(query) = fts_query(input) else {
        return Ok(Vec::new());
    };
    let mut stmt = conn.prepare(
        "SELECT entity, entity_id,
             highlight(search_index, 2, char(2), char(3)),
             snippet(search_index, 3, char(2), char(3), '…', 16)
         FROM search_index WHERE search_index MATCH ?1
         ORDER BY bm25(search_index, 0, 0, 8.0, 1.0) LIMIT ?2",
    )?;
    let rows = stmt.query_map(rusqlite::params![query, limit], |row| {
        Ok(Hit {
            entity: row.get(0)?,
            id: row.get(1)?,
            title: row.get(2)?,
            snippet: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Rebuilds the index from the source tables (PRD §11.3). Mirrors the triggers
/// in `migrations/0002_external_brain.sql` and `0003_focus.sql` and `0004_planning.sql`.
pub fn rebuild(tx: &Transaction) -> Result<()> {
    tx.execute_batch(
        "DELETE FROM search_index;
         INSERT INTO search_index (entity, entity_id, title, body)
             SELECT 'task', id, title, concat_ws(char(10), next_action, description)
             FROM tasks WHERE deleted_at IS NULL;
         INSERT INTO search_index (entity, entity_id, title, body)
             SELECT 'project', id, name, description FROM projects WHERE deleted_at IS NULL;
         INSERT INTO search_index (entity, entity_id, title, body)
             SELECT kind, id, coalesce(journal_date, title), body_md
             FROM notes WHERE deleted_at IS NULL;
         INSERT INTO search_index (entity, entity_id, title, body)
             SELECT 'inbox', id, title, body FROM inbox_items
             WHERE deleted_at IS NULL AND processed_at IS NULL;
         INSERT INTO search_index (entity, entity_id, title, body)
             SELECT 'context', t.id, t.title, concat_ws(char(10), c.progress, c.decisions,
                 c.blockers, c.open_questions, c.next_action)
             FROM session_contexts c JOIN tasks t ON t.id = c.task_id
             WHERE t.deleted_at IS NULL AND c.rowid = (
                 SELECT rowid FROM session_contexts
                 WHERE task_id = t.id AND deleted_at IS NULL
                 ORDER BY created_at DESC, rowid DESC LIMIT 1);
         INSERT INTO search_index (entity, entity_id, title, body)
             SELECT 'plan', id, local_date, concat_ws(char(10), planning_note, reflection)
             FROM daily_plans
             WHERE deleted_at IS NULL AND coalesce(planning_note, reflection) IS NOT NULL;
         INSERT INTO search_index (search_index) VALUES ('optimize');",
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::focus::{self, ContextInput};
    use crate::db::inbox::{self, Capture};
    use crate::db::notes::{self, NoteInput};
    use crate::db::tasks::{self, TaskInput};
    use crate::db::Db;

    fn seed(db: &Db) -> String {
        db.write(|tx, s| {
            let t = tasks::create(
                tx,
                &TaskInput {
                    title: "Fix flaky login test".into(),
                    next_action: Some("Re-run with tracing on".into()),
                    ..Default::default()
                },
                s,
            )?;
            notes::create(
                tx,
                &NoteInput {
                    title: "Tracing setup".into(),
                    body: "Use the OpenTelemetry collector for tracing.".into(),
                },
                s,
            )?;
            notes::save_journal(tx, "2026-12-09", "Spent the morning on tracing.", s)?;
            inbox::capture(
                tx,
                &Capture {
                    kind: "idea".into(),
                    title: "Café tracing dashboard".into(),
                    body: None,
                },
                s,
            )?;
            focus::save_context(
                tx,
                &ContextInput {
                    task_id: Some(t.id.clone()),
                    decisions: Some("Keep the tracing sampler at ten percent".into()),
                    ..Default::default()
                },
                s,
            )?;
            Ok(t.id)
        })
        .unwrap()
    }

    fn entities(db: &Db, q: &str) -> Vec<String> {
        let mut e: Vec<String> = db
            .with(|c| search(c, q, 20))
            .unwrap()
            .into_iter()
            .map(|h| h.entity)
            .collect();
        e.sort();
        e
    }

    #[test]
    fn finds_tasks_notes_journal_inbox_and_contexts_by_prefix() {
        let db = Db::open_in_memory().unwrap();
        seed(&db);
        assert_eq!(
            entities(&db, "trac"),
            ["context", "inbox", "journal", "note", "task"]
        );
        assert_eq!(entities(&db, "login tracing"), ["context", "task"]);
        assert_eq!(entities(&db, "sampler"), ["context"]);
        assert_eq!(entities(&db, "cafe"), ["inbox"]); // diacritics ignored
        assert!(entities(&db, "   ").is_empty());
    }

    #[test]
    fn highlights_matches_with_markers() {
        let db = Db::open_in_memory().unwrap();
        seed(&db);
        let hits = db.with(|c| search(c, "flaky", 5)).unwrap();
        assert_eq!(hits[0].title, "Fix \u{2}flaky\u{3} login test");
    }

    #[test]
    fn fts_syntax_is_taken_literally() {
        let db = Db::open_in_memory().unwrap();
        seed(&db);
        for q in ["\"", "AND", "NEAR(", "a:b", "*", "-x"] {
            assert!(db.with(|c| search(c, q, 5)).is_ok(), "{q}");
        }
    }

    #[test]
    fn deleted_items_drop_out_and_rebuild_matches_the_live_index() {
        let db = Db::open_in_memory().unwrap();
        let task_id = seed(&db);
        db.write(|tx, s| tasks::delete(tx, &task_id, s)).unwrap();
        let before = entities(&db, "trac");
        assert_eq!(before, ["inbox", "journal", "note"]);

        db.write(|tx, _| rebuild(tx)).unwrap();
        assert_eq!(entities(&db, "trac"), before);

        // Restored, it comes back with its context, in both indexes.
        db.write(|tx, s| tasks::restore(tx, &task_id, s)).unwrap();
        let live = entities(&db, "trac");
        assert_eq!(live, ["context", "inbox", "journal", "note", "task"]);
        db.write(|tx, _| rebuild(tx)).unwrap();
        assert_eq!(entities(&db, "trac"), live);
    }
}
