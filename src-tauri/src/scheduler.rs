//! Delivers reminders, the morning "due today" note (FR-08.2, FR-08.5) and the
//! "drifted off" nudge (`nudge.rs`).
//!
//! A thread checks every 30 seconds against the wall clock, so delivery
//! survives sleep, and anything that came due while Chitta was closed is
//! delivered once at the next start.

use std::time::Duration;

use chrono::{Local, Timelike};
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::db::{reminders, settings, Db};
use crate::nudge::Nudger;

const TICK: Duration = Duration::from_secs(30);

pub fn start(app: &AppHandle) {
    let app = app.clone();
    let mut nudger = Nudger::new(crate::timer::now_ms());
    std::thread::spawn(move || loop {
        let local = Local::now();
        let today = local.format("%Y-%m-%d").to_string();
        let nudge = app.state::<Db>().with(|c| {
            let prefs = settings::preferences(c)?;
            nudger.check(c, &prefs, &today, crate::timer::now_ms())
        });
        match nudge {
            Ok(Some(n)) => show(&app, &n),
            Ok(None) => {}
            Err(e) => eprintln!("Couldn't check for a nudge: {e}"),
        }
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
            Ok(notices) => notices.iter().for_each(|n| show(&app, n)),
            Err(e) => eprintln!("Couldn't check reminders: {e}"),
        }
        std::thread::sleep(TICK);
    });
}

fn show(app: &AppHandle, notice: &reminders::Notice) {
    let shown = app
        .notification()
        .builder()
        .title(&notice.title)
        .body(&notice.body)
        .show();
    if let Err(e) = shown {
        eprintln!("Couldn't show a notification: {e}");
    }
}
