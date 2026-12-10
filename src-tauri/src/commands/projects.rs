use tauri::State;

use crate::db::projects::{self, Area, Project, ProjectInput};
use crate::db::Db;

#[tauri::command]
pub fn list_projects(db: State<'_, Db>, include_archived: bool) -> Result<Vec<Project>, String> {
    db.with(|c| projects::list(c, include_archived))
}

#[tauri::command]
pub fn get_project(db: State<'_, Db>, id: String) -> Result<Project, String> {
    db.with(|c| projects::get(c, &id))
}

#[tauri::command]
pub fn create_project(db: State<'_, Db>, input: ProjectInput) -> Result<Project, String> {
    db.write(|tx, s| projects::create(tx, &input, s))
}

#[tauri::command]
pub fn update_project(
    db: State<'_, Db>,
    id: String,
    input: ProjectInput,
) -> Result<Project, String> {
    db.write(|tx, s| projects::update(tx, &id, &input, s))
}

#[tauri::command]
pub fn set_project_status(
    db: State<'_, Db>,
    id: String,
    status: String,
) -> Result<Project, String> {
    db.write(|tx, s| projects::set_status(tx, &id, &status, s))
}

#[tauri::command]
pub fn set_project_archived(
    db: State<'_, Db>,
    id: String,
    archived: bool,
) -> Result<Project, String> {
    db.write(|tx, s| projects::set_archived(tx, &id, archived, s))
}

#[tauri::command]
pub fn list_areas(db: State<'_, Db>) -> Result<Vec<Area>, String> {
    db.with(|c| projects::list_areas(c))
}

#[tauri::command]
pub fn create_area(db: State<'_, Db>, name: String) -> Result<Area, String> {
    db.write(|tx, s| projects::create_area(tx, &name, s))
}

#[tauri::command]
pub fn rename_area(db: State<'_, Db>, id: String, name: String) -> Result<(), String> {
    db.write(|tx, s| projects::rename_area(tx, &id, &name, s))
}

#[tauri::command]
pub fn archive_area(db: State<'_, Db>, id: String) -> Result<(), String> {
    db.write(|tx, s| projects::archive_area(tx, &id, s))
}
