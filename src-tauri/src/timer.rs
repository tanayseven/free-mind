//! The focus session deadline, kept in Rust so the "time's up" notification
//! fires even when the window is hidden (PRD §6.1, FR-04.7).
//!
//! Each schedule starts a thread that sleeps in short steps and checks the wall
//! clock after each, so a laptop sleeping through the deadline notifies on wake
//! instead of late by the time it slept. A newer schedule, from any transition,
//! makes older threads exit.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::db::focus::Session;
use crate::db::{settings, Db};

/// The longest the thread sleeps before checking the clock again.
const STEP: Duration = Duration::from_secs(15);

#[derive(Default)]
pub struct FocusTimer {
    generation: AtomicU64,
}

pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

impl FocusTimer {
    /// Follows the session's new state: replaces any pending deadline with
    /// this session's, if it's running with time left.
    pub fn schedule(&self, app: &AppHandle, session: Option<&Session>) {
        let generation = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        crate::mobile::follow_focus(app, session, now_ms());
        #[cfg(desktop)]
        {
            let focusing = session.is_some_and(|s| s.status == crate::focus::Status::Running);
            if let Err(e) = crate::tray::show_focus(app, focusing) {
                eprintln!("Couldn't update the tray icon: {e}");
            }
        }
        let Some(session) = session else { return };
        let Some(deadline) = session.clock().ok().and_then(|c| c.deadline()) else {
            return;
        };
        // Time that ran out while Chitta was closed: the restart prompt covers it.
        if deadline <= now_ms() {
            return;
        }
        let app = app.clone();
        let session_id = session.id.clone();
        let what = session
            .task_title
            .clone()
            .or_else(|| session.objective.clone())
            .unwrap_or_default();
        std::thread::spawn(move || loop {
            if app.state::<FocusTimer>().generation.load(Ordering::SeqCst) != generation {
                return;
            }
            let remaining = deadline - now_ms();
            if remaining <= 0 {
                notify(&app, &session_id, &what);
                return;
            }
            std::thread::sleep(STEP.min(Duration::from_millis(remaining as u64)));
        });
    }
}

fn notify(app: &AppHandle, session_id: &str, what: &str) {
    let _ = app.emit("focus-due", session_id);
    // Android's deadline alarm notifies there, even with Chitta stopped.
    if cfg!(target_os = "android") {
        return;
    }
    let wanted = app
        .state::<Db>()
        .with(|c| settings::preferences(c))
        .map(|p| p.notify_focus)
        .unwrap_or(true);
    if !wanted {
        return;
    }
    let result = app
        .notification()
        .builder()
        .title("Focus time is up")
        .body(if what.is_empty() {
            "Note where you left off before you switch.".to_string()
        } else {
            format!("{what}: note where you left off before you switch.")
        })
        .show();
    if let Err(e) = result {
        eprintln!("Couldn't show the focus notification: {e}");
    }
}
