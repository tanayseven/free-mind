//! Tauri command handlers. Each is thin: it reads state, calls into a module,
//! and returns `Result<T, String>` so the frontend gets a rejected promise with
//! a readable message on failure.
//!
//! Commands that talk to the daemon or show an admin prompt are `async` so they
//! run off the main thread and don't freeze the window.

pub mod app;
pub mod blocking;
pub mod data;
pub mod focus;
pub mod inbox;
pub mod notes;
pub mod planning;
pub mod projects;
pub mod settings;
pub mod tasks;
