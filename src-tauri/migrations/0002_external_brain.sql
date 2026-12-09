-- Phase 1: inbox, tasks, projects, areas, notes, journal, links, change log
-- and full-text search. Syncable tables carry the common metadata columns
-- (see docs/DATA_MODEL.md). Dates without a time (due, deferred, journal) are
-- local calendar days, 'YYYY-MM-DD'.

CREATE TABLE areas (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    archived_at TEXT,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    deleted_at  TEXT,
    device_id   TEXT NOT NULL,
    version     INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE projects (
    id          TEXT PRIMARY KEY,
    area_id     TEXT REFERENCES areas (id),
    name        TEXT NOT NULL,
    description TEXT,
    status      TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'done')),
    archived_at TEXT,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    deleted_at  TEXT,
    device_id   TEXT NOT NULL,
    version     INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE inbox_items (
    id                  TEXT PRIMARY KEY,
    kind                TEXT NOT NULL CHECK (kind IN ('task', 'note', 'idea', 'question', 'reminder')),
    title               TEXT NOT NULL,
    body                TEXT,
    origin_device_id    TEXT NOT NULL,
    processed_at        TEXT,
    processed_into_type TEXT CHECK (processed_into_type IN ('task', 'note', 'project', 'archive')),
    processed_into_id   TEXT,
    created_at          TEXT NOT NULL,
    updated_at          TEXT NOT NULL,
    deleted_at          TEXT,
    device_id           TEXT NOT NULL,
    version             INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE tasks (
    id                TEXT PRIMARY KEY,
    title             TEXT NOT NULL,
    description       TEXT,
    status            TEXT NOT NULL DEFAULT 'todo' CHECK (status IN ('todo', 'doing', 'waiting', 'done')),
    priority          TEXT CHECK (priority IN ('low', 'medium', 'high')),
    project_id        TEXT REFERENCES projects (id),
    next_action       TEXT,
    estimated_minutes INTEGER CHECK (estimated_minutes > 0),
    energy_level      TEXT CHECK (energy_level IN ('low', 'medium', 'high')),
    interest_level    INTEGER CHECK (interest_level BETWEEN 1 AND 5),
    due_date          TEXT,
    deferred_until    TEXT,
    completed_at      TEXT,
    archived_at       TEXT,
    origin_device_id  TEXT NOT NULL,
    created_at        TEXT NOT NULL,
    updated_at        TEXT NOT NULL,
    deleted_at        TEXT,
    device_id         TEXT NOT NULL,
    version           INTEGER NOT NULL DEFAULT 1
);

CREATE INDEX tasks_project ON tasks (project_id);
CREATE INDEX tasks_due ON tasks (due_date);

-- Append-only history of each task (FR-02.6). Never updated or deleted.
CREATE TABLE task_events (
    id           TEXT PRIMARY KEY,
    task_id      TEXT NOT NULL REFERENCES tasks (id),
    kind         TEXT NOT NULL,
    payload_json TEXT NOT NULL DEFAULT '{}',
    at           TEXT NOT NULL,
    device_id    TEXT NOT NULL
);

CREATE INDEX task_events_task ON task_events (task_id, at);

CREATE TABLE notes (
    id               TEXT PRIMARY KEY,
    kind             TEXT NOT NULL DEFAULT 'note' CHECK (kind IN ('note', 'journal')),
    title            TEXT NOT NULL DEFAULT '',
    body_md          TEXT NOT NULL DEFAULT '',
    journal_date     TEXT,
    origin_device_id TEXT NOT NULL,
    created_at       TEXT NOT NULL,
    updated_at       TEXT NOT NULL,
    deleted_at       TEXT,
    device_id        TEXT NOT NULL,
    version          INTEGER NOT NULL DEFAULT 1,
    CHECK ((kind = 'journal') = (journal_date IS NOT NULL))
);

CREATE UNIQUE INDEX notes_one_journal_per_day ON notes (journal_date)
    WHERE kind = 'journal' AND deleted_at IS NULL;

-- Links from a note to a task or project (FR-07.3).
CREATE TABLE links (
    id         TEXT PRIMARY KEY,
    from_type  TEXT NOT NULL CHECK (from_type IN ('note')),
    from_id    TEXT NOT NULL,
    to_type    TEXT NOT NULL CHECK (to_type IN ('task', 'project')),
    to_id      TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT,
    device_id  TEXT NOT NULL,
    version    INTEGER NOT NULL DEFAULT 1
);

CREATE UNIQUE INDEX links_unique ON links (from_type, from_id, to_type, to_id)
    WHERE deleted_at IS NULL;
CREATE INDEX links_to ON links (to_type, to_id);

-- Every change to a syncable row, written by the triggers below in the same
-- transaction as the change. Unused until sync (Phase 5).
CREATE TABLE change_log (
    seq       INTEGER PRIMARY KEY AUTOINCREMENT,
    entity    TEXT NOT NULL,
    entity_id TEXT NOT NULL,
    op        TEXT NOT NULL CHECK (op IN ('insert', 'update', 'delete')),
    version   INTEGER NOT NULL,
    at        TEXT NOT NULL,
    synced_at TEXT
);

CREATE INDEX change_log_unsynced ON change_log (seq) WHERE synced_at IS NULL;

CREATE TRIGGER areas_log_insert AFTER INSERT ON areas BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('area', NEW.id, 'insert', NEW.version, NEW.updated_at);
END;
CREATE TRIGGER areas_log_update AFTER UPDATE ON areas BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('area', NEW.id,
        CASE WHEN NEW.deleted_at IS NOT NULL AND OLD.deleted_at IS NULL THEN 'delete' ELSE 'update' END, NEW.version, NEW.updated_at);
END;

CREATE TRIGGER projects_log_insert AFTER INSERT ON projects BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('project', NEW.id, 'insert', NEW.version, NEW.updated_at);
END;
CREATE TRIGGER projects_log_update AFTER UPDATE ON projects BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('project', NEW.id,
        CASE WHEN NEW.deleted_at IS NOT NULL AND OLD.deleted_at IS NULL THEN 'delete' ELSE 'update' END, NEW.version, NEW.updated_at);
END;

CREATE TRIGGER inbox_items_log_insert AFTER INSERT ON inbox_items BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('inbox_item', NEW.id, 'insert', NEW.version, NEW.updated_at);
END;
CREATE TRIGGER inbox_items_log_update AFTER UPDATE ON inbox_items BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('inbox_item', NEW.id,
        CASE WHEN NEW.deleted_at IS NOT NULL AND OLD.deleted_at IS NULL THEN 'delete' ELSE 'update' END, NEW.version, NEW.updated_at);
END;

CREATE TRIGGER tasks_log_insert AFTER INSERT ON tasks BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('task', NEW.id, 'insert', NEW.version, NEW.updated_at);
END;
CREATE TRIGGER tasks_log_update AFTER UPDATE ON tasks BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('task', NEW.id,
        CASE WHEN NEW.deleted_at IS NOT NULL AND OLD.deleted_at IS NULL THEN 'delete' ELSE 'update' END, NEW.version, NEW.updated_at);
END;

CREATE TRIGGER task_events_log_insert AFTER INSERT ON task_events BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('task_event', NEW.id, 'insert', 1, NEW.at);
END;

CREATE TRIGGER notes_log_insert AFTER INSERT ON notes BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('note', NEW.id, 'insert', NEW.version, NEW.updated_at);
END;
CREATE TRIGGER notes_log_update AFTER UPDATE ON notes BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('note', NEW.id,
        CASE WHEN NEW.deleted_at IS NOT NULL AND OLD.deleted_at IS NULL THEN 'delete' ELSE 'update' END, NEW.version, NEW.updated_at);
END;

CREATE TRIGGER links_log_insert AFTER INSERT ON links BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('link', NEW.id, 'insert', NEW.version, NEW.updated_at);
END;
CREATE TRIGGER links_log_update AFTER UPDATE ON links BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('link', NEW.id,
        CASE WHEN NEW.deleted_at IS NOT NULL AND OLD.deleted_at IS NULL THEN 'delete' ELSE 'update' END, NEW.version, NEW.updated_at);
END;

CREATE TRIGGER blocked_websites_log_insert AFTER INSERT ON blocked_websites BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('blocked_website', NEW.id, 'insert', NEW.version, NEW.updated_at);
END;
CREATE TRIGGER blocked_websites_log_update AFTER UPDATE ON blocked_websites BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('blocked_website', NEW.id,
        CASE WHEN NEW.deleted_at IS NOT NULL AND OLD.deleted_at IS NULL THEN 'delete' ELSE 'update' END, NEW.version, NEW.updated_at);
END;

-- Full-text search over tasks, projects, notes, journal entries and unsorted
-- inbox items (FR-07.4, FR-07.5). Kept current by triggers; it holds no data
-- of its own, so it can be rebuilt from the tables at any time.
CREATE VIRTUAL TABLE search_index USING fts5 (
    entity UNINDEXED,
    entity_id UNINDEXED,
    title,
    body,
    tokenize = 'unicode61 remove_diacritics 2'
);

CREATE TRIGGER tasks_search_insert AFTER INSERT ON tasks WHEN NEW.deleted_at IS NULL BEGIN
    INSERT INTO search_index (entity, entity_id, title, body)
    VALUES ('task', NEW.id, NEW.title, concat_ws(char(10), NEW.next_action, NEW.description));
END;
CREATE TRIGGER tasks_search_update AFTER UPDATE ON tasks BEGIN
    DELETE FROM search_index WHERE entity = 'task' AND entity_id = OLD.id;
    INSERT INTO search_index (entity, entity_id, title, body)
    SELECT 'task', NEW.id, NEW.title, concat_ws(char(10), NEW.next_action, NEW.description)
    WHERE NEW.deleted_at IS NULL;
END;

CREATE TRIGGER projects_search_insert AFTER INSERT ON projects WHEN NEW.deleted_at IS NULL BEGIN
    INSERT INTO search_index (entity, entity_id, title, body)
    VALUES ('project', NEW.id, NEW.name, NEW.description);
END;
CREATE TRIGGER projects_search_update AFTER UPDATE ON projects BEGIN
    DELETE FROM search_index WHERE entity = 'project' AND entity_id = OLD.id;
    INSERT INTO search_index (entity, entity_id, title, body)
    SELECT 'project', NEW.id, NEW.name, NEW.description WHERE NEW.deleted_at IS NULL;
END;

CREATE TRIGGER notes_search_insert AFTER INSERT ON notes WHEN NEW.deleted_at IS NULL BEGIN
    INSERT INTO search_index (entity, entity_id, title, body)
    VALUES (NEW.kind, NEW.id, coalesce(NEW.journal_date, NEW.title), NEW.body_md);
END;
CREATE TRIGGER notes_search_update AFTER UPDATE ON notes BEGIN
    DELETE FROM search_index WHERE entity = OLD.kind AND entity_id = OLD.id;
    INSERT INTO search_index (entity, entity_id, title, body)
    SELECT NEW.kind, NEW.id, coalesce(NEW.journal_date, NEW.title), NEW.body_md WHERE NEW.deleted_at IS NULL;
END;

CREATE TRIGGER inbox_items_search_insert AFTER INSERT ON inbox_items
    WHEN NEW.deleted_at IS NULL AND NEW.processed_at IS NULL BEGIN
    INSERT INTO search_index (entity, entity_id, title, body)
    VALUES ('inbox', NEW.id, NEW.title, NEW.body);
END;
CREATE TRIGGER inbox_items_search_update AFTER UPDATE ON inbox_items BEGIN
    DELETE FROM search_index WHERE entity = 'inbox' AND entity_id = OLD.id;
    INSERT INTO search_index (entity, entity_id, title, body)
    SELECT 'inbox', NEW.id, NEW.title, NEW.body WHERE NEW.deleted_at IS NULL AND NEW.processed_at IS NULL;
END;
