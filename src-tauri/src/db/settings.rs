//! Key-value settings, each stored as JSON.

use rusqlite::{params, Connection, OptionalExtension};
use serde::{de::DeserializeOwned, Serialize};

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
