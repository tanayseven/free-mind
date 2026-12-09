//! Local SQLite database: the user's data, in the app data directory.
//!
//! Only the app opens it; the privileged daemon never does. Schema changes are
//! numbered SQL files under `migrations/`, applied in order and tracked with
//! `PRAGMA user_version`.

pub mod settings;
pub mod websites;

use std::path::Path;
use std::sync::Mutex;

use chrono::{SecondsFormat, Utc};
use rusqlite::Connection;

/// Every migration, in order. Never edit one that has shipped; add a new file.
const MIGRATIONS: &[&str] = &[include_str!("../../migrations/0001_init.sql")];

pub const FILE_NAME: &str = "chitta.db";

pub struct Db {
    conn: Mutex<Connection>,
    device_id: String,
}

impl Db {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        Self::init(Connection::open(path)?)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> rusqlite::Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(mut conn: Connection) -> rusqlite::Result<Self> {
        // WAL keeps reads fast during writes and survives a crash mid-write.
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", true)?;
        migrate(&mut conn)?;
        let now = now();
        let device_id = settings::device_id(&conn, &now)?;
        websites::seed_defaults(&mut conn, &device_id, &now)?;
        Ok(Self {
            conn: Mutex::new(conn),
            device_id,
        })
    }

    /// Runs `f` with the connection. Callers wanting several writes to succeed
    /// or fail together open a transaction inside `f`.
    pub fn with<T>(
        &self,
        f: impl FnOnce(&mut Connection) -> rusqlite::Result<T>,
    ) -> Result<T, String> {
        let mut conn = self.conn.lock().map_err(|e| e.to_string())?;
        f(&mut conn).map_err(|e| e.to_string())
    }

    pub fn device_id(&self) -> &str {
        &self.device_id
    }
}

/// Current time as stored in the database: UTC, RFC 3339, milliseconds.
pub fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn migrate(conn: &mut Connection) -> rusqlite::Result<()> {
    let current: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let current = current as usize;
    if current > MIGRATIONS.len() {
        // Opened by an older build after a newer one migrated it. Refuse rather
        // than write data the newer schema doesn't expect.
        return Err(rusqlite::Error::InvalidParameterName(format!(
            "database schema version {current} is newer than this version of Chitta supports ({})",
            MIGRATIONS.len()
        )));
    }
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", (index + 1) as i64)?;
        tx.commit()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn user_version(db: &Db) -> usize {
        db.with(|c| c.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0)))
            .unwrap() as usize
    }

    #[test]
    fn fresh_database_is_migrated_to_latest() {
        let db = Db::open_in_memory().unwrap();
        assert_eq!(user_version(&db), MIGRATIONS.len());
    }

    #[test]
    fn reopening_keeps_data_and_device_id() {
        let dir = std::env::temp_dir().join(format!("chitta-test-{}", ulid::Ulid::generate()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(FILE_NAME);

        let first = Db::open(&path).unwrap();
        let device = first.device_id().to_string();
        first
            .with(|c| settings::set(c, "unblock_waiting", &45u32, &now()))
            .unwrap();
        drop(first);

        let second = Db::open(&path).unwrap();
        assert_eq!(second.device_id(), device);
        assert_eq!(
            second
                .with(|c| settings::get::<u32>(c, "unblock_waiting"))
                .unwrap(),
            Some(45)
        );
        drop(second);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn refuses_a_database_from_a_newer_version() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.pragma_update(None, "user_version", MIGRATIONS.len() as i64 + 1)
            .unwrap();
        assert!(migrate(&mut conn).is_err());
    }
}
