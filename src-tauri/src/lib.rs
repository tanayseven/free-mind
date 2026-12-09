mod blocking;
mod commands;
#[cfg(desktop)]
pub mod daemon;
mod db;
mod focus;
// Distraction blocking and the tray are desktop only.
#[cfg(desktop)]
mod hosts;
#[cfg(desktop)]
mod install;
#[cfg(desktop)]
mod ipc;
mod mobile;
mod nudge;
mod scheduler;
mod timer;
#[cfg(desktop)]
mod tray;

use tauri::Manager;

use commands::{
    app, blocking as block, data, focus as focus_cmd, inbox, notes, planning, projects, settings,
    tasks,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(mobile::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let db = db::Db::open(&dir.join(db::FILE_NAME))
                .map_err(|e| format!("Couldn't open the Chitta database: {e}"))?;
            // A session left running before a restart keeps its deadline.
            let open = db
                .with(|c| db::focus::active(c, timer::now_ms()))
                .ok()
                .flatten();
            app.manage(db);
            // Before the first schedule, which sets the tray icon.
            #[cfg(desktop)]
            tray::create(app.handle())?;
            app.manage(timer::FocusTimer::default());
            app.state::<timer::FocusTimer>()
                .schedule(app.handle(), open.as_ref());
            scheduler::start(app.handle());
            Ok(())
        })
        // Closing the window hides it; the app keeps running in the tray.
        .on_window_event(|_window, _event| {
            #[cfg(desktop)]
            if let tauri::WindowEvent::CloseRequested { api, .. } = _event {
                api.prevent_close();
                let _ = _window.hide();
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
            settings::load_preferences,
            settings::save_preferences,
            app::environment,
            inbox::capture,
            inbox::list_inbox,
            inbox::process_inbox_item,
            inbox::unarchive_inbox_item,
            tasks::list_tasks,
            tasks::list_project_tasks,
            tasks::task_counts,
            tasks::get_task,
            tasks::create_task,
            tasks::update_task,
            tasks::set_task_status,
            tasks::defer_task,
            tasks::set_task_archived,
            tasks::delete_task,
            tasks::restore_task,
            tasks::task_history,
            projects::list_projects,
            projects::get_project,
            projects::create_project,
            projects::update_project,
            projects::set_project_status,
            projects::set_project_archived,
            projects::list_areas,
            projects::create_area,
            projects::rename_area,
            projects::archive_area,
            notes::list_notes,
            notes::get_note,
            notes::create_note,
            notes::update_note,
            notes::delete_note,
            notes::restore_note,
            notes::get_journal,
            notes::save_journal,
            notes::list_journal,
            notes::link_note,
            notes::unlink_note,
            notes::note_links,
            notes::linked_notes,
            data::search,
            data::rebuild_search_index,
            data::export_data,
            focus_cmd::active_session,
            focus_cmd::start_session,
            focus_cmd::pause_session,
            focus_cmd::resume_session,
            focus_cmd::end_session,
            focus_cmd::save_context,
            focus_cmd::task_contexts,
            focus_cmd::resume_card,
            focus_cmd::recent_resume_cards,
            focus_cmd::catch_distraction,
            focus_cmd::list_distractions,
            focus_cmd::review_distraction,
            planning::get_plan,
            planning::set_plan_energy,
            planning::set_plan_note,
            planning::set_reflection,
            planning::dismiss_reflection,
            planning::add_priority,
            planning::remove_priority,
            planning::reorder_priorities,
            planning::carry_over,
            planning::suggest_tasks,
            planning::create_reminder,
            planning::task_reminders,
            planning::delete_reminder,
            mobile::sync_device,
            mobile::take_launch_action,
            mobile::alarm_access,
            mobile::open_alarm_settings,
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
