//! Projects and the areas of responsibility that group them (FR-02.2).

use rusqlite::{params, Connection, Row, Transaction};
use serde::{Deserialize, Serialize};

use super::tasks::clean;
use super::{new_id, Error, Result, Stamp};

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Area {
    pub id: String,
    pub name: String,
    pub archived_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub area_id: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub status: String,
    pub archived_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    /// Open tasks that aren't archived.
    pub open_tasks: i64,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectInput {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub area_id: Option<String>,
}

const PROJECT_COLUMNS: &str = "p.id, p.area_id, p.name, p.description, p.status, p.archived_at,
    p.created_at, p.updated_at,
    (SELECT count(*) FROM tasks t WHERE t.project_id = p.id AND t.deleted_at IS NULL
        AND t.archived_at IS NULL AND t.status != 'done')";

fn project_from_row(row: &Row) -> rusqlite::Result<Project> {
    Ok(Project {
        id: row.get(0)?,
        area_id: row.get(1)?,
        name: row.get(2)?,
        description: row.get(3)?,
        status: row.get(4)?,
        archived_at: row.get(5)?,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
        open_tasks: row.get(8)?,
    })
}

fn required(name: &str, what: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(Error::Invalid(format!("{what} needs a name")));
    }
    Ok(name.to_string())
}

pub fn get(conn: &Connection, id: &str) -> Result<Project> {
    Ok(conn.query_row(
        &format!(
            "SELECT {PROJECT_COLUMNS} FROM projects p WHERE p.id = ?1 AND p.deleted_at IS NULL"
        ),
        [id],
        project_from_row,
    )?)
}

/// Live projects, active first, then by name. Archived ones only on request.
pub fn list(conn: &Connection, include_archived: bool) -> Result<Vec<Project>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {PROJECT_COLUMNS} FROM projects p
         WHERE p.deleted_at IS NULL AND (?1 OR p.archived_at IS NULL)
         ORDER BY p.archived_at IS NOT NULL, p.status = 'done', p.name COLLATE NOCASE"
    ))?;
    let rows = stmt.query_map([include_archived], project_from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn create(tx: &Transaction, input: &ProjectInput, stamp: &Stamp) -> Result<Project> {
    let name = required(&input.name, "A project")?;
    let id = new_id();
    tx.execute(
        "INSERT INTO projects (id, area_id, name, description, created_at, updated_at, device_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?5, ?6)",
        params![
            id,
            clean(&input.area_id),
            name,
            clean(&input.description),
            stamp.now,
            stamp.device_id
        ],
    )?;
    get(tx, &id)
}

pub fn update(tx: &Transaction, id: &str, input: &ProjectInput, stamp: &Stamp) -> Result<Project> {
    let name = required(&input.name, "A project")?;
    get(tx, id)?;
    tx.execute(
        "UPDATE projects SET name = ?2, description = ?3, area_id = ?4, updated_at = ?5,
             device_id = ?6, version = version + 1
         WHERE id = ?1",
        params![
            id,
            name,
            clean(&input.description),
            clean(&input.area_id),
            stamp.now,
            stamp.device_id
        ],
    )?;
    get(tx, id)
}

/// `active` or `done`. Finishing a project leaves its tasks as they are.
pub fn set_status(tx: &Transaction, id: &str, status: &str, stamp: &Stamp) -> Result<Project> {
    if !["active", "done"].contains(&status) {
        return Err(Error::Invalid(format!("Unknown project status: {status}")));
    }
    get(tx, id)?;
    tx.execute(
        "UPDATE projects SET status = ?2, updated_at = ?3, device_id = ?4, version = version + 1
         WHERE id = ?1",
        params![id, status, stamp.now, stamp.device_id],
    )?;
    get(tx, id)
}

pub fn set_archived(tx: &Transaction, id: &str, archived: bool, stamp: &Stamp) -> Result<Project> {
    get(tx, id)?;
    tx.execute(
        "UPDATE projects SET archived_at = ?2, updated_at = ?3, device_id = ?4,
             version = version + 1
         WHERE id = ?1",
        params![
            id,
            archived.then_some(&stamp.now),
            stamp.now,
            stamp.device_id
        ],
    )?;
    get(tx, id)
}

pub fn list_areas(conn: &Connection) -> Result<Vec<Area>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, archived_at FROM areas
         WHERE deleted_at IS NULL AND archived_at IS NULL ORDER BY name COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(Area {
            id: row.get(0)?,
            name: row.get(1)?,
            archived_at: row.get(2)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn create_area(tx: &Transaction, name: &str, stamp: &Stamp) -> Result<Area> {
    let name = required(name, "An area")?;
    let id = new_id();
    tx.execute(
        "INSERT INTO areas (id, name, created_at, updated_at, device_id) VALUES (?1, ?2, ?3, ?3, ?4)",
        params![id, name, stamp.now, stamp.device_id],
    )?;
    Ok(Area {
        id,
        name,
        archived_at: None,
    })
}

pub fn rename_area(tx: &Transaction, id: &str, name: &str, stamp: &Stamp) -> Result<()> {
    let name = required(name, "An area")?;
    let changed = tx.execute(
        "UPDATE areas SET name = ?2, updated_at = ?3, device_id = ?4, version = version + 1
         WHERE id = ?1 AND deleted_at IS NULL",
        params![id, name, stamp.now, stamp.device_id],
    )?;
    if changed == 0 {
        return Err(Error::NotFound);
    }
    Ok(())
}

/// Archives the area. Its projects stay, without an area.
pub fn archive_area(tx: &Transaction, id: &str, stamp: &Stamp) -> Result<()> {
    tx.execute(
        "UPDATE areas SET archived_at = ?2, updated_at = ?2, device_id = ?3, version = version + 1
         WHERE id = ?1 AND deleted_at IS NULL",
        params![id, stamp.now, stamp.device_id],
    )?;
    tx.execute(
        "UPDATE projects SET area_id = NULL, updated_at = ?2, device_id = ?3, version = version + 1
         WHERE area_id = ?1 AND deleted_at IS NULL",
        params![id, stamp.now, stamp.device_id],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{tasks, Db};

    fn input(name: &str) -> ProjectInput {
        ProjectInput {
            name: name.into(),
            ..Default::default()
        }
    }

    #[test]
    fn projects_count_their_open_tasks() {
        let db = Db::open_in_memory().unwrap();
        let p = db
            .write(|tx, s| {
                let p = create(tx, &input("Website"), s)?;
                for title in ["a", "b"] {
                    tasks::create(
                        tx,
                        &tasks::TaskInput {
                            title: title.into(),
                            project_id: Some(p.id.clone()),
                            ..Default::default()
                        },
                        s,
                    )?;
                }
                get(tx, &p.id)
            })
            .unwrap();
        assert_eq!(p.open_tasks, 2);
    }

    #[test]
    fn archived_projects_are_hidden_unless_asked_for() {
        let db = Db::open_in_memory().unwrap();
        db.write(|tx, s| {
            create(tx, &input("Live"), s)?;
            let old = create(tx, &input("Old"), s)?;
            set_archived(tx, &old.id, true, s)
        })
        .unwrap();
        assert_eq!(db.with(|c| list(c, false)).unwrap().len(), 1);
        assert_eq!(db.with(|c| list(c, true)).unwrap().len(), 2);
    }

    #[test]
    fn archiving_an_area_keeps_its_projects() {
        let db = Db::open_in_memory().unwrap();
        let p = db
            .write(|tx, s| {
                let area = create_area(tx, "Work", s)?;
                let p = create(
                    tx,
                    &ProjectInput {
                        area_id: Some(area.id.clone()),
                        ..input("Launch")
                    },
                    s,
                )?;
                archive_area(tx, &area.id, s)?;
                get(tx, &p.id)
            })
            .unwrap();
        assert_eq!(p.area_id, None);
        assert!(db.with(|c| list_areas(c)).unwrap().is_empty());
    }

    #[test]
    fn names_are_required() {
        let db = Db::open_in_memory().unwrap();
        assert!(db.write(|tx, s| create(tx, &input(" "), s)).is_err());
        assert!(db.write(|tx, s| create_area(tx, "", s)).is_err());
    }
}
