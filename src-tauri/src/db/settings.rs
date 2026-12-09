//! Key-value settings, each stored as JSON.

use rusqlite::{params, Connection, OptionalExtension};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

const DEVICE_ID: &str = "device_id";

pub fn get<T: DeserializeOwned>(conn: &Connection, key: &str) -> rusqlite::Result<Option<T>> {
    let json: Option<String> = conn
        .query_row(
            "SELECT value_json FROM settings WHERE key = ?1",
            [key],
            |row| row.get(0),
        )
        .optional()?;
    // A value that no longer parses (type changed between versions) reads as
    // unset, so the caller's default applies instead of failing to start.
    Ok(json.and_then(|j| serde_json::from_str(&j).ok()))
}

pub fn set<T: Serialize>(
    conn: &Connection,
    key: &str,
    value: &T,
    now: &str,
) -> rusqlite::Result<()> {
    let json = serde_json::to_string(value)
        .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
    conn.execute(
        "INSERT INTO settings (key, value_json, updated_at) VALUES (?1, ?2, ?3)
         ON CONFLICT (key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
        params![key, json, now],
    )?;
    Ok(())
}

/// This installation's ID, created on first run. Recorded on every row it
/// writes, so synced data can say which device it came from.
pub fn device_id(conn: &Connection, now: &str) -> rusqlite::Result<String> {
    if let Some(id) = get::<String>(conn, DEVICE_ID)? {
        return Ok(id);
    }
    let id = ulid::Ulid::generate().to_string();
    set(conn, DEVICE_ID, &id, now)?;
    Ok(id)
}

/// What Chitta may interrupt the user with. Each kind can be turned off on its
/// own (FR-08.3).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Preferences {
    /// "Focus time is up" at the end of a planned session.
    pub notify_focus: bool,
    /// Reminders the user set.
    pub notify_reminders: bool,
    /// One morning note listing what's due today.
    pub notify_due: bool,
    /// Offer an end-of-day reflection on Home.
    pub reflection_prompt: bool,
    /// Local time after which the reflection is offered, `HH:MM`.
    pub reflection_after: String,
    /// A nudge back to today's open tasks after a stretch with no progress
    /// and no focus session (`nudge.rs`).
    pub nudge: bool,
    /// How long that stretch is, in minutes.
    pub nudge_after_minutes: u32,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            notify_focus: true,
            notify_reminders: true,
            notify_due: true,
            reflection_prompt: true,
            reflection_after: "17:00".into(),
            nudge: true,
            nudge_after_minutes: 5,
        }
    }
}

const PREFERENCES: &str = "preferences";

pub fn preferences(conn: &Connection) -> rusqlite::Result<Preferences> {
    Ok(get(conn, PREFERENCES)?.unwrap_or_default())
}

pub fn set_preferences(conn: &Connection, prefs: &Preferences, now: &str) -> rusqlite::Result<()> {
    set(conn, PREFERENCES, prefs, now)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    #[test]
    fn missing_and_unparsable_values_read_as_unset() {
        let db = Db::open_in_memory().unwrap();
        db.with(|c| {
            assert_eq!(get::<u32>(c, "nope")?, None);
            set(c, "wait", &"not a number", "t")?;
            assert_eq!(get::<u32>(c, "wait")?, None);
            set(c, "wait", &10u32, "t")?;
            assert_eq!(get::<u32>(c, "wait")?, Some(10));
            Ok::<_, rusqlite::Error>(())
        })
        .unwrap();
    }

    #[test]
    fn device_id_is_stable() {
        let db = Db::open_in_memory().unwrap();
        let again = db.with(|c| device_id(c, "t")).unwrap();
        assert_eq!(again, db.device_id());
    }
}
