use tauri::State;

use crate::db::tasks::{self, Counts, Task, TaskEvent, TaskInput, View};
use crate::db::Db;

/// `today` is the user's local date (`YYYY-MM-DD`); the frontend knows it best.
#[tauri::command]
pub fn list_tasks(db: State<'_, Db>, view: View, today: String) -> Result<Vec<Task>, String> {
    db.with(|c| tasks::list(c, view, &today))
}

#[tauri::command]
pub fn list_project_tasks(db: State<'_, Db>, project_id: String) -> Result<Vec<Task>, String> {
    db.with(|c| tasks::list_for_project(c, &project_id))
}

#[tauri::command]
pub fn task_counts(db: State<'_, Db>, today: String) -> Result<Counts, String> {
    db.with(|c| tasks::counts(c, &today))
}

#[tauri::command]
pub fn get_task(db: State<'_, Db>, id: String) -> Result<Task, String> {
    db.with(|c| tasks::get(c, &id))
}

#[tauri::command]
pub fn create_task(db: State<'_, Db>, input: TaskInput) -> Result<Task, String> {
    db.write(|tx, s| tasks::create(tx, &input, s))
}

#[tauri::command]
pub fn update_task(db: State<'_, Db>, id: String, input: TaskInput) -> Result<Task, String> {
    db.write(|tx, s| tasks::update(tx, &id, &input, s))
}

#[tauri::command]
pub fn set_task_status(db: State<'_, Db>, id: String, status: String) -> Result<Task, String> {
    db.write(|tx, s| tasks::set_status(tx, &id, &status, s))
}

#[tauri::command]
pub fn defer_task(db: State<'_, Db>, id: String, until: Option<String>) -> Result<Task, String> {
    db.write(|tx, s| tasks::defer(tx, &id, until, s))
}

#[tauri::command]
pub fn set_task_archived(db: State<'_, Db>, id: String, archived: bool) -> Result<Task, String> {
    db.write(|tx, s| tasks::set_archived(tx, &id, archived, s))
}

#[tauri::command]
pub fn delete_task(db: State<'_, Db>, id: String) -> Result<(), String> {
    db.write(|tx, s| tasks::delete(tx, &id, s))
}

#[tauri::command]
pub fn restore_task(db: State<'_, Db>, id: String) -> Result<Task, String> {
    db.write(|tx, s| tasks::restore(tx, &id, s))
}

#[tauri::command]
pub fn task_history(db: State<'_, Db>, id: String) -> Result<Vec<TaskEvent>, String> {
    db.with(|c| tasks::events(c, &id))
}
