use serde::Serialize;
use tauri::AppHandle;

use crate::tray;

#[derive(Serialize)]
pub struct Environment {
    platform: String,
    arch: String,
}

#[tauri::command]
pub fn set_status_icon(app: AppHandle, status: tray::Status) -> Result<(), String> {
    tray::set_status(&app, status).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn environment() -> Environment {
    // Map Rust's OS name onto Go's runtime.GOOS values the frontend expects.
    let platform = match std::env::consts::OS {
        "macos" => "darwin".to_string(),
        other => other.to_string(),
    };
    Environment {
        platform,
        arch: std::env::consts::ARCH.to_string(),
    }
}
