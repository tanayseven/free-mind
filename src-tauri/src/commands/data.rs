use std::path::PathBuf;

use tauri::State;

use crate::db::search::{self, Hit};
use crate::db::{self, export, Db};

#[tauri::command]
pub fn search(db: State<'_, Db>, query: String, limit: i64) -> Result<Vec<Hit>, String> {
    db.with(|c| search::search(c, &query, limit.clamp(1, 100)))
}

#[tauri::command]
pub fn rebuild_search_index(db: State<'_, Db>) -> Result<(), String> {
    db.write(|tx, _| search::rebuild(tx))
}

/// Exports into a new folder inside `dir` (picked by the user) and returns its path.
#[tauri::command(async)]
pub fn export_data(db: State<'_, Db>, dir: PathBuf) -> Result<String, String> {
    let path = db.with(|c| export::export(c, &dir, &db::now()))?;
    Ok(path.display().to_string())
}
