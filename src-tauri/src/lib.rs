mod blocking;
mod commands;
pub mod daemon;
mod db;
mod hosts;
mod install;
mod ipc;
mod tray;

use tauri::Manager;

use commands::{app, blocking as block, settings};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let db = db::Db::open(&dir.join(db::FILE_NAME))
                .map_err(|e| format!("Couldn't open the Chitta database: {e}"))?;
            app.manage(db);
            tray::create(app.handle())?;
            Ok(())
        })
        // Closing the window hides it; the app keeps running in the tray.
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            block::connect_to_daemon,
            block::check_blocking,
            block::check_daemon_installed,
            block::install_and_start_daemon,
            block::start_blocking,
            block::stop_blocking,
            block::load_blocked_websites,
            block::save_blocked_websites,
            settings::load_settings,
            settings::save_settings,
            app::set_status_icon,
            app::environment,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app, _event| {
            // Clicking the Dock icon brings the hidden window back.
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen { .. } = _event {
                tray::show_main_window(_app);
            }
        });
}
