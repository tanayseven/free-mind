//! Distraction blocking. The hosts-file daemon exists only on desktop; on
//! Android and iOS the daemon commands answer that blocking isn't available,
//! and the website list is still kept (it syncs with desktop later).

use tauri::State;

use crate::db::websites::{self, WebsiteEntry};
use crate::db::{self, Db};
#[cfg(desktop)]
use crate::ipc::{self, Request};
#[cfg(desktop)]
use crate::{blocking, hosts, install};

#[cfg(mobile)]
const UNAVAILABLE: &str = "Website blocking is only available on desktop";

/// Errors when the daemon is missing, outdated or unreachable; the frontend
/// then offers to (re)install it.
#[cfg(desktop)]
#[tauri::command(async)]
pub fn connect_to_daemon() -> Result<(), String> {
    if !install::is_current() {
        return Err("The blocking helper is not installed or is outdated".into());
    }
    ipc::send(&Request::Ping)
}

/// Reads the hosts file directly (no daemon round trip), so it is cheap to poll.
#[cfg(desktop)]
#[tauri::command]
pub fn check_blocking() -> bool {
    hosts::is_blocking()
}

#[cfg(desktop)]
#[tauri::command]
pub fn check_daemon_installed() -> bool {
    install::is_installed()
}

#[cfg(desktop)]
#[tauri::command(async)]
pub fn install_and_start_daemon() -> Result<(), String> {
    install::install().map_err(|e| e.to_string())
}

/// Blocks the enabled sites from the stored website list.
#[cfg(desktop)]
#[tauri::command(async)]
pub fn start_blocking(db: State<'_, Db>) -> Result<(), String> {
    let domains = blocking::enabled_domains(&db)?;
    ipc::send(&Request::Block { domains })
}

#[cfg(desktop)]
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

#[cfg(mobile)]
#[tauri::command]
pub fn connect_to_daemon() -> Result<(), String> {
    Err(UNAVAILABLE.into())
}

#[cfg(mobile)]
#[tauri::command]
pub fn check_blocking() -> bool {
    false
}

#[cfg(mobile)]
#[tauri::command]
pub fn check_daemon_installed() -> bool {
    false
}

#[cfg(mobile)]
#[tauri::command]
pub fn install_and_start_daemon() -> Result<(), String> {
    Err(UNAVAILABLE.into())
}

#[cfg(mobile)]
#[tauri::command]
pub fn start_blocking() -> Result<(), String> {
    Err(UNAVAILABLE.into())
}

#[cfg(mobile)]
#[tauri::command]
pub fn stop_blocking() -> Result<(), String> {
    Err(UNAVAILABLE.into())
}
