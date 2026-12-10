-- Phase 2: focus sessions, session context (resume cards) and the distraction
-- catcher. Times are UTC RFC 3339; durations are milliseconds.

-- One row per focus session (PRD §9.4). Elapsed time is computed from
-- timestamps, never counted by a ticking timer:
--   elapsed = accumulated_ms + (now - last_resumed_at, while running)
CREATE TABLE focus_sessions (
    id              TEXT PRIMARY KEY,
    task_id         TEXT REFERENCES tasks (id),
    objective       TEXT,
    status          TEXT NOT NULL CHECK (status IN ('running', 'paused', 'ended')),
    -- NULL for an open-ended session.
    planned_ms      INTEGER CHECK (planned_ms > 0),
    started_at      TEXT NOT NULL,
    ended_at        TEXT,
    accumulated_ms  INTEGER NOT NULL DEFAULT 0 CHECK (accumulated_ms >= 0),
    last_resumed_at TEXT,
    end_reason      TEXT CHECK (end_reason IN ('completed', 'stopped', 'interrupted')),
    -- Distraction blocking was turned on for this session.
    block_sites     INTEGER NOT NULL DEFAULT 0 CHECK (block_sites IN (0, 1)),
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    deleted_at      TEXT,
    device_id       TEXT NOT NULL,
    version         INTEGER NOT NULL DEFAULT 1,
    CHECK ((status = 'running') = (last_resumed_at IS NOT NULL)),
    CHECK ((status = 'ended') = (ended_at IS NOT NULL AND end_reason IS NOT NULL))
);

-- At most one session is open at a time.
CREATE UNIQUE INDEX focus_sessions_one_open ON focus_sessions ((1))
    WHERE status != 'ended' AND deleted_at IS NULL;
CREATE INDEX focus_sessions_task ON focus_sessions (task_id, started_at);

-- Where the user left off (FR-06.x). Append-only: an edit is a new row, and
-- the newest row for a task is its resume card.
CREATE TABLE session_contexts (
    id             TEXT PRIMARY KEY,
    session_id     TEXT REFERENCES focus_sessions (id),
    task_id        TEXT REFERENCES tasks (id),
    progress       TEXT,
    decisions      TEXT,
    blockers       TEXT,
    open_questions TEXT,
    next_action    TEXT,
    created_at     TEXT NOT NULL,
    updated_at     TEXT NOT NULL,
    deleted_at     TEXT,
    device_id      TEXT NOT NULL,
    version        INTEGER NOT NULL DEFAULT 1,
    CHECK (session_id IS NOT NULL OR task_id IS NOT NULL)
);

CREATE INDEX session_contexts_task ON session_contexts (task_id, created_at);
CREATE INDEX session_contexts_session ON session_contexts (session_id);

-- Thoughts caught during a session without leaving it (FR-05.x). Reviewed at
-- the end: sent to the inbox or dismissed.
CREATE TABLE distractions (
    id            TEXT PRIMARY KEY,
    session_id    TEXT NOT NULL REFERENCES focus_sessions (id),
    text          TEXT NOT NULL,
    reviewed_at   TEXT,
    inbox_item_id TEXT REFERENCES inbox_items (id),
    created_at    TEXT NOT NULL,
    updated_at    TEXT NOT NULL,
    deleted_at    TEXT,
    device_id     TEXT NOT NULL,
    version       INTEGER NOT NULL DEFAULT 1
);

CREATE INDEX distractions_session ON distractions (session_id, created_at);

CREATE TRIGGER focus_sessions_log_insert AFTER INSERT ON focus_sessions BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('focus_session', NEW.id, 'insert', NEW.version, NEW.updated_at);
END;
CREATE TRIGGER focus_sessions_log_update AFTER UPDATE ON focus_sessions BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('focus_session', NEW.id,
        CASE WHEN NEW.deleted_at IS NOT NULL AND OLD.deleted_at IS NULL THEN 'delete' ELSE 'update' END, NEW.version, NEW.updated_at);
END;

CREATE TRIGGER session_contexts_log_insert AFTER INSERT ON session_contexts BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('session_context', NEW.id, 'insert', NEW.version, NEW.updated_at);
END;
CREATE TRIGGER session_contexts_log_update AFTER UPDATE ON session_contexts BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('session_context', NEW.id,
        CASE WHEN NEW.deleted_at IS NOT NULL AND OLD.deleted_at IS NULL THEN 'delete' ELSE 'update' END, NEW.version, NEW.updated_at);
END;

CREATE TRIGGER distractions_log_insert AFTER INSERT ON distractions BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('distraction', NEW.id, 'insert', NEW.version, NEW.updated_at);
END;
CREATE TRIGGER distractions_log_update AFTER UPDATE ON distractions BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('distraction', NEW.id,
        CASE WHEN NEW.deleted_at IS NOT NULL AND OLD.deleted_at IS NULL THEN 'delete' ELSE 'update' END, NEW.version, NEW.updated_at);
END;

-- Search covers each task's current context (its newest row), indexed under
-- the task's id so a hit opens the task. Contexts without a task aren't indexed.
CREATE TRIGGER session_contexts_search_insert AFTER INSERT ON session_contexts
    WHEN NEW.task_id IS NOT NULL AND NEW.deleted_at IS NULL BEGIN
    DELETE FROM search_index WHERE entity = 'context' AND entity_id = NEW.task_id;
    INSERT INTO search_index (entity, entity_id, title, body)
    SELECT 'context', t.id, t.title,
        concat_ws(char(10), NEW.progress, NEW.decisions, NEW.blockers, NEW.open_questions, NEW.next_action)
    FROM tasks t WHERE t.id = NEW.task_id AND t.deleted_at IS NULL;
END;

-- Follow the task: drop the context entry when it's deleted, retitle it when renamed.
CREATE TRIGGER tasks_context_search_update AFTER UPDATE OF title, deleted_at ON tasks BEGIN
    DELETE FROM search_index WHERE entity = 'context' AND entity_id = OLD.id;
    INSERT INTO search_index (entity, entity_id, title, body)
    SELECT 'context', NEW.id, NEW.title,
        concat_ws(char(10), c.progress, c.decisions, c.blockers, c.open_questions, c.next_action)
    FROM session_contexts c
    WHERE NEW.deleted_at IS NULL AND c.rowid = (
        SELECT rowid FROM session_contexts
        WHERE task_id = NEW.id AND deleted_at IS NULL
        ORDER BY created_at DESC, rowid DESC LIMIT 1);
END;
