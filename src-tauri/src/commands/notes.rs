use tauri::State;

use crate::db::notes::{self, Linked, Note, NoteInput};
use crate::db::Db;

#[tauri::command]
pub fn list_notes(db: State<'_, Db>) -> Result<Vec<Note>, String> {
    db.with(|c| notes::list(c))
}

#[tauri::command]
pub fn get_note(db: State<'_, Db>, id: String) -> Result<Note, String> {
    db.with(|c| notes::get(c, &id))
}

#[tauri::command]
pub fn create_note(db: State<'_, Db>, input: NoteInput) -> Result<Note, String> {
    db.write(|tx, s| notes::create(tx, &input, s))
}

#[tauri::command]
pub fn update_note(db: State<'_, Db>, id: String, input: NoteInput) -> Result<Note, String> {
    db.write(|tx, s| notes::update(tx, &id, &input, s))
}

#[tauri::command]
pub fn delete_note(db: State<'_, Db>, id: String) -> Result<(), String> {
    db.write(|tx, s| notes::delete(tx, &id, s))
}

#[tauri::command]
pub fn restore_note(db: State<'_, Db>, id: String) -> Result<Note, String> {
    db.write(|tx, s| notes::restore(tx, &id, s))
}

#[tauri::command]
pub fn get_journal(db: State<'_, Db>, date: String) -> Result<Option<Note>, String> {
    db.with(|c| notes::journal(c, &date))
}

#[tauri::command]
pub fn save_journal(db: State<'_, Db>, date: String, body: String) -> Result<Option<Note>, String> {
    db.write(|tx, s| notes::save_journal(tx, &date, &body, s))
}

#[tauri::command]
pub fn list_journal(db: State<'_, Db>, limit: i64) -> Result<Vec<Note>, String> {
    db.with(|c| notes::list_journal(c, limit))
}

#[tauri::command]
pub fn link_note(
    db: State<'_, Db>,
    note_id: String,
    entity: String,
    id: String,
) -> Result<(), String> {
    db.write(|tx, s| notes::link(tx, &note_id, &entity, &id, s))
}

#[tauri::command]
pub fn unlink_note(
    db: State<'_, Db>,
    note_id: String,
    entity: String,
    id: String,
) -> Result<(), String> {
    db.write(|tx, s| notes::unlink(tx, &note_id, &entity, &id, s))
}

#[tauri::command]
pub fn note_links(db: State<'_, Db>, note_id: String) -> Result<Vec<Linked>, String> {
    db.with(|c| notes::links_from(c, &note_id))
}

#[tauri::command]
pub fn linked_notes(db: State<'_, Db>, entity: String, id: String) -> Result<Vec<Linked>, String> {
    db.with(|c| notes::links_to(c, &entity, &id))
}
