-- Settings: one JSON value per key. Device-local, never synced.
CREATE TABLE settings (
    key        TEXT PRIMARY KEY,
    value_json TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- Websites for distraction blocking. Carries the common sync metadata
-- (see docs/DATA_MODEL.md): rows are tombstoned with deleted_at, not deleted.
CREATE TABLE blocked_websites (
    id         TEXT PRIMARY KEY,
    domain     TEXT NOT NULL,
    category   TEXT NOT NULL,
    enabled    INTEGER NOT NULL DEFAULT 1,
    position   INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT,
    device_id  TEXT NOT NULL,
    version    INTEGER NOT NULL DEFAULT 1
);

CREATE INDEX blocked_websites_live ON blocked_websites (position) WHERE deleted_at IS NULL;
