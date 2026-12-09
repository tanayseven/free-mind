use serde::{Deserialize, Serialize};
use tauri::State;

use crate::blocking;
use crate::db::{self, settings as store, Db};

const UNBLOCK_WAITING: &str = "unblock_waiting";
const DEFAULT_UNBLOCK_WAITING: u32 = 30;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    /// Seconds Free mode makes the user wait before unblocking.
    unblock_waiting: u32,
    /// Whether distraction blocking is turned on (opt-in).
    blocking_enabled: bool,
}

#[tauri::command]
pub fn load_settings(db: State<'_, Db>) -> Result<AppSettings, String> {
    Ok(AppSettings {
        unblock_waiting: db
            .with(|c| store::get(c, UNBLOCK_WAITING))?
            .unwrap_or(DEFAULT_UNBLOCK_WAITING),
        blocking_enabled: blocking::is_enabled(&db)?,
    })
}

#[tauri::command]
pub fn save_settings(db: State<'_, Db>, settings: AppSettings) -> Result<(), String> {
    let now = db::now();
    db.with(|c| {
        let tx = c.transaction()?;
        store::set(&tx, UNBLOCK_WAITING, &settings.unblock_waiting, &now)?;
        store::set(&tx, blocking::ENABLED, &settings.blocking_enabled, &now)?;
        tx.commit()
    })
}

#[tauri::command]
pub fn load_preferences(db: State<'_, Db>) -> Result<store::Preferences, String> {
    db.with(|c| store::preferences(c))
}

#[tauri::command]
pub fn save_preferences(db: State<'_, Db>, preferences: store::Preferences) -> Result<(), String> {
    let valid = chrono::NaiveTime::parse_from_str(&preferences.reflection_after, "%H:%M").is_ok();
    if !valid {
        return Err("The reflection time must look like 17:00".into());
    }
    db.with(|c| store::set_preferences(c, &preferences, &db::now()))
}
