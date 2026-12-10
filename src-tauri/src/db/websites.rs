//! The website list used for distraction blocking.

use std::collections::HashMap;

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

use super::settings;

/// Set once the defaults have been written, so a user who deletes every site
/// doesn't get them back on the next start.
const SEEDED: &str = "websites_seeded";

const DEFAULT_WEBSITES: &[(&str, &[&str])] = &[
    (
        "Social",
        &[
            "facebook.com",
            "instagram.com",
            "x.com",
            "twitter.com",
            "tiktok.com",
            "reddit.com",
            "snapchat.com",
            "pinterest.com",
            "linkedin.com",
            "threads.net",
            "bsky.app",
            "tumblr.com",
        ],
    ),
    (
        "News",
        &[
            "news.google.com",
            "cnn.com",
            "bbc.com",
            "bbc.co.uk",
            "nytimes.com",
            "theguardian.com",
            "foxnews.com",
            "washingtonpost.com",
            "reuters.com",
            "news.ycombinator.com",
            "buzzfeed.com",
        ],
    ),
    (
        "Video",
        &[
            "youtube.com",
            "netflix.com",
            "twitch.tv",
            "primevideo.com",
            "disneyplus.com",
            "hulu.com",
            "max.com",
            "hotstar.com",
            "vimeo.com",
            "9gag.com",
        ],
    ),
];

/// One row per site; `www.` variants are added only when blocking.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WebsiteEntry {
    pub id: String,
    pub domain: String,
    pub category: String,
    pub enabled: bool,
}

pub fn seed_defaults(conn: &mut Connection, device_id: &str, now: &str) -> rusqlite::Result<()> {
    if settings::get::<bool>(conn, SEEDED)?.unwrap_or(false) {
        return Ok(());
    }
    let defaults: Vec<WebsiteEntry> = DEFAULT_WEBSITES
        .iter()
        .flat_map(|(category, domains)| {
            domains.iter().map(|domain| WebsiteEntry {
                id: ulid::Ulid::generate().to_string(),
                domain: domain.to_string(),
                category: category.to_string(),
                enabled: true,
            })
        })
        .collect();
    let tx = conn.transaction()?;
    replace_all(&tx, &defaults, device_id, now)?;
    settings::set(&tx, SEEDED, &true, now)?;
    tx.commit()
}

pub fn list(conn: &Connection) -> rusqlite::Result<Vec<WebsiteEntry>> {
    let mut stmt = conn.prepare(
        "SELECT id, domain, category, enabled FROM blocked_websites
         WHERE deleted_at IS NULL ORDER BY position",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(WebsiteEntry {
            id: row.get(0)?,
            domain: row.get(1)?,
            category: row.get(2)?,
            enabled: row.get(3)?,
        })
    })?;
    rows.collect()
}

/// Makes the stored list equal `entries`, in their order: changed rows are
/// updated (and their version bumped), new ones inserted, and missing ones
/// tombstoned. Call it inside a transaction.
pub fn replace_all(
    conn: &Connection,
    entries: &[WebsiteEntry],
    device_id: &str,
    now: &str,
) -> rusqlite::Result<()> {
    let existing: HashMap<String, (WebsiteEntry, i64)> = {
        let mut stmt = conn.prepare(
            "SELECT id, domain, category, enabled, position FROM blocked_websites
             WHERE deleted_at IS NULL",
        )?;
        let rows = stmt.query_map([], |row| {
            let entry = WebsiteEntry {
                id: row.get(0)?,
                domain: row.get(1)?,
                category: row.get(2)?,
                enabled: row.get(3)?,
            };
            Ok((entry.id.clone(), (entry, row.get(4)?)))
        })?;
        rows.collect::<rusqlite::Result<_>>()?
    };

    for (position, entry) in entries.iter().enumerate() {
        let position = position as i64;
        match existing.get(&entry.id) {
            Some((old, old_position)) if old == entry && *old_position == position => {}
            Some(_) => {
                conn.execute(
                    "UPDATE blocked_websites
                     SET domain = ?2, category = ?3, enabled = ?4, position = ?5,
                         updated_at = ?6, device_id = ?7, version = version + 1
                     WHERE id = ?1",
                    params![
                        entry.id,
                        entry.domain,
                        entry.category,
                        entry.enabled,
                        position,
                        now,
                        device_id
                    ],
                )?;
            }
            None => {
                // An ID seen before (tombstoned) comes back to life.
                conn.execute(
                    "INSERT INTO blocked_websites
                         (id, domain, category, enabled, position, created_at, updated_at, device_id)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6, ?7)
                     ON CONFLICT (id) DO UPDATE SET
                         domain = excluded.domain, category = excluded.category,
                         enabled = excluded.enabled, position = excluded.position,
                         updated_at = excluded.updated_at, device_id = excluded.device_id,
                         deleted_at = NULL, version = version + 1",
                    params![
                        entry.id,
                        entry.domain,
                        entry.category,
                        entry.enabled,
                        position,
                        now,
                        device_id
                    ],
                )?;
            }
        }
    }

    for id in existing.keys() {
        if !entries.iter().any(|e| &e.id == id) {
            conn.execute(
                "UPDATE blocked_websites
                 SET deleted_at = ?2, updated_at = ?2, device_id = ?3, version = version + 1
                 WHERE id = ?1",
                params![id, now, device_id],
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn entry(id: &str, domain: &str, enabled: bool) -> WebsiteEntry {
        WebsiteEntry {
            id: id.into(),
            domain: domain.into(),
            category: "Other".into(),
            enabled,
        }
    }

    fn save(db: &Db, entries: &[WebsiteEntry]) {
        db.with(|c| {
            let tx = c.transaction()?;
            replace_all(&tx, entries, "dev", "t2")?;
            tx.commit()
        })
        .unwrap();
    }

    fn version_and_deleted(db: &Db, id: &str) -> (i64, Option<String>) {
        db.with(|c| {
            c.query_row(
                "SELECT version, deleted_at FROM blocked_websites WHERE id = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
        })
        .unwrap()
    }

    #[test]
    fn new_database_is_seeded_once_with_one_row_per_site() {
        let db = Db::open_in_memory().unwrap();
        let seeded = db.with(|c| list(c)).unwrap();
        assert!(!seeded.is_empty());
        assert!(seeded.iter().all(|w| !w.domain.starts_with("www.")));

        // Emptying the list must stick.
        save(&db, &[]);
        db.with(|c| seed_defaults(c, "dev", "t3")).unwrap();
        assert!(db.with(|c| list(c)).unwrap().is_empty());
    }

    #[test]
    fn replace_all_keeps_order_and_tombstones_removed_rows() {
        let db = Db::open_in_memory().unwrap();
        save(&db, &[entry("a", "a.com", true), entry("b", "b.com", true)]);
        save(
            &db,
            &[entry("b", "b.com", false), entry("c", "c.com", true)],
        );

        assert_eq!(
            db.with(|c| list(c)).unwrap(),
            [entry("b", "b.com", false), entry("c", "c.com", true)]
        );
        let (version, deleted) = version_and_deleted(&db, "a");
        assert_eq!(version, 2);
        assert!(deleted.is_some());
        assert_eq!(version_and_deleted(&db, "b").0, 2);
    }

    #[test]
    fn unchanged_rows_keep_their_version() {
        let db = Db::open_in_memory().unwrap();
        let list = [entry("a", "a.com", true)];
        save(&db, &list);
        save(&db, &list);
        assert_eq!(version_and_deleted(&db, "a").0, 1);
    }

    #[test]
    fn a_removed_row_can_come_back() {
        let db = Db::open_in_memory().unwrap();
        save(&db, &[entry("a", "a.com", true)]);
        save(&db, &[]);
        save(&db, &[entry("a", "a.com", true)]);
        assert_eq!(db.with(|c| list(c)).unwrap(), [entry("a", "a.com", true)]);
        assert_eq!(version_and_deleted(&db, "a"), (3, None));
    }
}
