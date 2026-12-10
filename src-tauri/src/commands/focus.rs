use tauri::{AppHandle, State};

use crate::db::focus::{self, Context, ContextInput, Distraction, ResumeCard, Session, StartInput};
use crate::db::Db;
use crate::focus::EndReason;
use crate::timer::{now_ms, FocusTimer};

/// The running or paused session, if any: on startup, the restart prompt.
#[tauri::command]
pub fn active_session(db: State<'_, Db>) -> Result<Option<Session>, String> {
    db.with(|c| focus::active(c, now_ms()))
}

#[tauri::command]
pub fn start_session(
    app: AppHandle,
    db: State<'_, Db>,
    timer: State<'_, FocusTimer>,
    input: StartInput,
) -> Result<Session, String> {
    let session = db.write(|tx, s| focus::start(tx, &input, s))?;
    timer.schedule(&app, Some(&session));
    Ok(session)
}

#[tauri::command]
pub fn pause_session(
    app: AppHandle,
    db: State<'_, Db>,
    timer: State<'_, FocusTimer>,
    id: String,
) -> Result<Session, String> {
    let session = db.write(|tx, s| focus::pause(tx, &id, s))?;
    timer.schedule(&app, Some(&session));
    Ok(session)
}

#[tauri::command]
pub fn resume_session(
    app: AppHandle,
    db: State<'_, Db>,
    timer: State<'_, FocusTimer>,
    id: String,
) -> Result<Session, String> {
    let session = db.write(|tx, s| focus::resume(tx, &id, s))?;
    timer.schedule(&app, Some(&session));
    Ok(session)
}

#[tauri::command]
pub fn end_session(
    app: AppHandle,
    db: State<'_, Db>,
    timer: State<'_, FocusTimer>,
    id: String,
    reason: EndReason,
    complete_task: bool,
) -> Result<Session, String> {
    let session = db.write(|tx, s| focus::end(tx, &id, reason, complete_task, s))?;
    timer.schedule(&app, None);
    Ok(session)
}

#[tauri::command]
pub fn save_context(db: State<'_, Db>, input: ContextInput) -> Result<Option<Context>, String> {
    db.write(|tx, s| focus::save_context(tx, &input, s))
}

#[tauri::command]
pub fn task_contexts(db: State<'_, Db>, task_id: String) -> Result<Vec<Context>, String> {
    db.with(|c| focus::contexts(c, &task_id))
}

#[tauri::command]
pub fn resume_card(db: State<'_, Db>, task_id: String) -> Result<Option<ResumeCard>, String> {
    db.with(|c| focus::resume_card(c, &task_id, now_ms()))
}

#[tauri::command]
pub fn recent_resume_cards(db: State<'_, Db>, limit: i64) -> Result<Vec<ResumeCard>, String> {
    db.with(|c| focus::recent_cards(c, limit, now_ms()))
}

#[tauri::command]
pub fn catch_distraction(
    db: State<'_, Db>,
    session_id: String,
    text: String,
) -> Result<Distraction, String> {
    db.write(|tx, s| focus::catch_distraction(tx, &session_id, &text, s))
}

#[tauri::command]
pub fn list_distractions(
    db: State<'_, Db>,
    session_id: String,
) -> Result<Vec<Distraction>, String> {
    db.with(|c| focus::distractions(c, &session_id))
}

#[tauri::command]
pub fn review_distraction(
    db: State<'_, Db>,
    id: String,
    to_inbox: bool,
) -> Result<Distraction, String> {
    db.write(|tx, s| focus::review_distraction(tx, &id, to_inbox, s))
}
