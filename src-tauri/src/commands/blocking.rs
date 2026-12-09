use tauri::State;

use crate::db::websites::{self, WebsiteEntry};
use crate::db::{self, Db};
use crate::ipc::{self, Request};
use crate::{blocking, hosts, install};

/// Errors when the daemon is missing, outdated or unreachable; the frontend
/// then offers to (re)install it.
#[tauri::command(async)]
pub fn connect_to_daemon() -> Result<(), String> {
    if !install::is_current() {
        return Err("The blocking helper is not installed or is outdated".into());
    }
    ipc::send(&Request::Ping)
}

/// Reads the hosts file directly (no daemon round trip), so it is cheap to poll.
#[tauri::command]
pub fn check_blocking() -> bool {
    hosts::is_blocking()
}

#[tauri::command]
pub fn check_daemon_installed() -> bool {
    install::is_installed()
}

#[tauri::command(async)]
pub fn install_and_start_daemon() -> Result<(), String> {
    install::install().map_err(|e| e.to_string())
}

/// Blocks the enabled sites from the stored website list.
#[tauri::command(async)]
pub fn start_blocking(db: State<'_, Db>) -> Result<(), String> {
    let domains = blocking::enabled_domains(&db)?;
    ipc::send(&Request::Block { domains })
}

#[tauri::command(async)]
pub fn stop_blocking() -> Result<(), String> {
    ipc::send(&Request::Unblock)
}

#[tauri::command]
pub fn load_blocked_websites(db: State<'_, Db>) -> Result<Vec<WebsiteEntry>, String> {
    db.with(|c| websites::list(c))
}

#[tauri::command]
pub fn save_blocked_websites(db: State<'_, Db>, websites: Vec<WebsiteEntry>) -> Result<(), String> {
    let device_id = db.device_id().to_string();
    db.with(|c| {
        let tx = c.transaction()?;
        websites::replace_all(&tx, &websites, &device_id, &db::now())?;
        tx.commit()
    })
}
