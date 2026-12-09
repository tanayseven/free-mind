//! Android's native side: `ChittaPlugin` in `gen/android` (Kotlin) shows the
//! ongoing focus notification, delivers reminders through the alarm manager
//! while Chitta isn't running, feeds the priorities widget, and passes on what
//! the app was opened for (shared text, the Capture tile, the widget).
//!
//! On desktop every call here does nothing: Rust's own threads deliver
//! notifications there (`timer.rs`, `scheduler.rs`).

use serde::{Deserialize, Serialize};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{AppHandle, Manager, Wry};

use crate::db::focus::Session;
use crate::db::{settings, Db};
use crate::focus::Status;

/// What the app was opened for, taken once.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchAction {
    /// `capture`, `focus` or `share`.
    pub action: Option<String>,
    /// The shared text, for `share`.
    pub text: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FocusState {
    title: String,
    /// When a chronometer started at this time shows the focused time.
    base_ms: i64,
    deadline_ms: Option<i64>,
    notify: bool,
}

#[cfg(target_os = "android")]
struct Native(tauri::plugin::PluginHandle<Wry>);

pub fn init() -> TauriPlugin<Wry> {
    Builder::new("chitta")
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            {
                let handle = _api.register_android_plugin("tech.tanay.chitta", "ChittaPlugin")?;
                _app.manage(Native(handle));
            }
            Ok(())
        })
        .build()
}

#[cfg(target_os = "android")]
fn call<T: serde::de::DeserializeOwned>(
    app: &AppHandle,
    method: &str,
    payload: impl Serialize,
) -> Result<T, String> {
    app.state::<Native>()
        .0
        .run_mobile_plugin(method, payload)
        .map_err(|e| e.to_string())
}

/// Shows the ongoing focus notification while a session runs, and removes it
/// otherwise. The deadline alarm it sets says "time's up" even if Android
/// has stopped Chitta by then.
pub fn follow_focus(app: &AppHandle, session: Option<&Session>, now: i64) {
    let running = session.filter(|s| s.status == Status::Running);
    let state = running.and_then(|s| {
        let clock = s.clock().ok()?;
        Some(FocusState {
            title: s
                .task_title
                .clone()
                .or_else(|| s.objective.clone())
                .unwrap_or_else(|| "Focus".into()),
            base_ms: now - clock.elapsed(now),
            deadline_ms: clock.deadline(),
            notify: app
                .state::<Db>()
                .with(|c| settings::preferences(c))
                .map(|p| p.notify_focus)
                .unwrap_or(true),
        })
    });
    #[cfg(target_os = "android")]
    {
        let result = match state {
            Some(state) => call::<serde_json::Value>(app, "startFocus", state),
            None => call::<serde_json::Value>(app, "stopFocus", serde_json::json!({})),
        };
        if let Err(e) = result {
            eprintln!("Couldn't update the focus notification: {e}");
        }
    }
    #[cfg(not(target_os = "android"))]
    let _ = (app, state);
}

/// Brings the phone's native side up to date with the database: records the
/// reminders it delivered, hands it the ones still waiting, and refreshes the
/// widget with `date`'s priorities. Called at start and after changes.
#[tauri::command]
pub fn sync_device(app: AppHandle, date: String) -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        use crate::db::{planning, reminders};

        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Alarm {
            id: String,
            title: String,
            fire_at_ms: i64,
        }
        #[derive(Deserialize)]
        struct Delivered {
            ids: Vec<String>,
        }
        #[derive(Serialize)]
        struct Reminders {
            reminders: Vec<Alarm>,
            notify: bool,
        }
        #[derive(Serialize)]
        struct Widget {
            date: String,
            titles: Vec<String>,
        }
        let db = app.state::<Db>();
        let delivered: Delivered = call(&app, "takeDelivered", serde_json::json!({}))?;
        db.write(|tx, s| reminders::mark_delivered(tx, &delivered.ids, s))?;
        let pending = db.with(|c| reminders::pending(c))?;
        let notify = db
            .with(|c| settings::preferences(c))
            .map(|p| p.notify_reminders)
            .unwrap_or(true);
        let alarms = pending
            .into_iter()
            .filter_map(|r| {
                let at = chrono::DateTime::parse_from_rfc3339(&r.fire_at).ok()?;
                Some(Alarm {
                    id: r.id,
                    title: r.title,
                    fire_at_ms: at.timestamp_millis(),
                })
            })
            .collect();
        call::<serde_json::Value>(
            &app,
            "scheduleReminders",
            Reminders {
                reminders: alarms,
                notify,
            },
        )?;
        let plan = db.with(|c| planning::get(c, &date))?;
        let titles = plan
            .map(|p| p.items.into_iter().map(|i| i.task.title).collect())
            .unwrap_or_default();
        call::<serde_json::Value>(&app, "updateWidget", Widget { date, titles })?;
    }
    #[cfg(not(target_os = "android"))]
    let _ = (app, date);
    Ok(())
}

/// What the app was last opened for, if anything; cleared once read.
#[tauri::command]
pub fn take_launch_action(app: AppHandle) -> Result<LaunchAction, String> {
    #[cfg(target_os = "android")]
    return call(&app, "takeLaunchAction", serde_json::json!({}));
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        Ok(LaunchAction::default())
    }
}

/// What Android allows: notifications at all, and alarms at the exact time
/// (without it reminders can be a few minutes late). `None` on desktop.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AlarmAccess {
    pub notifications: bool,
    pub exact_alarms: bool,
}

#[tauri::command]
pub fn alarm_access(app: AppHandle) -> Result<Option<AlarmAccess>, String> {
    #[cfg(target_os = "android")]
    return call(&app, "alarmAccess", serde_json::json!({})).map(Some);
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        Ok(None)
    }
}

/// Opens Android's settings for `notifications` or `alarms`.
#[tauri::command]
pub fn open_alarm_settings(app: AppHandle, which: String) -> Result<(), String> {
    #[cfg(target_os = "android")]
    return call::<serde_json::Value>(&app, "openSettings", serde_json::json!({ "which": which }))
        .map(|_| ());
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, which);
        Err("Only on Android".into())
    }
}
