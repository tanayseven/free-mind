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
