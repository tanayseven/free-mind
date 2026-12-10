//! Daily planning and reminders. `date` is always the user's local date.

use tauri::State;

use crate::db::planning::{self, CarryOver, Energy, Plan, Suggestion};
use crate::db::reminders::{self, Reminder};
use crate::db::Db;

#[tauri::command]
pub fn get_plan(db: State<'_, Db>, date: String) -> Result<Option<Plan>, String> {
    db.with(|c| planning::get(c, &date))
}

#[tauri::command]
pub fn set_plan_energy(
    db: State<'_, Db>,
    date: String,
    energy: Option<Energy>,
) -> Result<Plan, String> {
    db.write(|tx, s| planning::set_energy(tx, &date, energy, s))
}

#[tauri::command]
pub fn set_plan_note(db: State<'_, Db>, date: String, note: String) -> Result<Plan, String> {
    db.write(|tx, s| planning::set_note(tx, &date, &note, s))
}

#[tauri::command]
pub fn set_reflection(db: State<'_, Db>, date: String, text: String) -> Result<Plan, String> {
    db.write(|tx, s| planning::set_reflection(tx, &date, &text, s))
}

#[tauri::command]
pub fn dismiss_reflection(db: State<'_, Db>, date: String) -> Result<Plan, String> {
    db.write(|tx, s| planning::dismiss_reflection(tx, &date, s))
}

#[tauri::command]
pub fn add_priority(
    db: State<'_, Db>,
    date: String,
    task_id: String,
    carried_from: Option<String>,
) -> Result<Plan, String> {
    db.write(|tx, s| planning::add(tx, &date, &task_id, carried_from.as_deref(), s))
}

#[tauri::command]
pub fn remove_priority(db: State<'_, Db>, date: String, task_id: String) -> Result<Plan, String> {
    db.write(|tx, s| planning::remove(tx, &date, &task_id, s))
}

#[tauri::command]
pub fn reorder_priorities(
    db: State<'_, Db>,
    date: String,
    task_ids: Vec<String>,
) -> Result<Plan, String> {
    db.write(|tx, s| planning::reorder(tx, &date, &task_ids, s))
}

#[tauri::command]
pub fn carry_over(db: State<'_, Db>, date: String) -> Result<Option<CarryOver>, String> {
    db.with(|c| planning::carry_over(c, &date))
}

#[tauri::command]
pub fn suggest_tasks(
    db: State<'_, Db>,
    date: String,
    energy: Option<Energy>,
    limit: usize,
) -> Result<Vec<Suggestion>, String> {
    db.with(|c| planning::suggest(c, &date, energy, limit))
}

#[tauri::command]
pub fn create_reminder(
    db: State<'_, Db>,
    task_id: String,
    fire_at: String,
    title: Option<String>,
) -> Result<Reminder, String> {
    db.write(|tx, s| reminders::create(tx, &task_id, &fire_at, title, s))
}

#[tauri::command]
pub fn task_reminders(db: State<'_, Db>, task_id: String) -> Result<Vec<Reminder>, String> {
    db.with(|c| reminders::for_task(c, &task_id))
}

#[tauri::command]
pub fn delete_reminder(db: State<'_, Db>, id: String) -> Result<(), String> {
    db.write(|tx, s| reminders::delete(tx, &id, s))
}
