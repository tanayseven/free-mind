use tauri::State;

use crate::db::inbox::{self, Capture, InboxItem, Processed, Target};
use crate::db::Db;

#[tauri::command]
pub fn capture(db: State<'_, Db>, capture: Capture) -> Result<InboxItem, String> {
    db.write(|tx, s| inbox::capture(tx, &capture, s))
}

#[tauri::command]
pub fn list_inbox(db: State<'_, Db>) -> Result<Vec<InboxItem>, String> {
    db.with(|c| inbox::list(c))
}

#[tauri::command]
pub fn process_inbox_item(
    db: State<'_, Db>,
    id: String,
    target: Target,
) -> Result<Processed, String> {
    db.write(|tx, s| inbox::process(tx, &id, target, s))
}

#[tauri::command]
pub fn unarchive_inbox_item(db: State<'_, Db>, id: String) -> Result<InboxItem, String> {
    db.write(|tx, s| inbox::unarchive(tx, &id, s))
}
