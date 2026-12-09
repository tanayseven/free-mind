//! Delivers reminders and the morning "due today" note (FR-08.2, FR-08.5).
//!
//! A thread checks every 30 seconds against the wall clock, so delivery
//! survives sleep, and anything that came due while Chitta was closed is
//! delivered once at the next start.

use std::time::Duration;

use chrono::{Local, Timelike};
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::db::{reminders, Db};

const TICK: Duration = Duration::from_secs(30);

pub fn start(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || loop {
        let local = Local::now();
        let today = local.format("%Y-%m-%d").to_string();
        let notices = app.state::<Db>().write(|tx, s| {
            // Android delivers reminders with alarms, which work while
            // Chitta isn't running (`mobile::sync_device`).
            if cfg!(target_os = "android") {
                reminders::collect_due(tx, &today, local.hour(), s)
            } else {
                reminders::collect(tx, &today, local.hour(), s)
            }
        });
        match notices {
            Ok(notices) => {
                for n in notices {
                    let shown = app
                        .notification()
                        .builder()
                        .title(&n.title)
                        .body(&n.body)
                        .show();
                    if let Err(e) = shown {
                        eprintln!("Couldn't show a reminder: {e}");
                    }
                }
            }
            Err(e) => eprintln!("Couldn't check reminders: {e}"),
        }
        std::thread::sleep(TICK);
    });
}
