-- Phase 3: daily plans (a few priorities, a note, an optional energy level and
-- an end-of-day reflection) and reminders.

CREATE TABLE daily_plans (
    id                      TEXT PRIMARY KEY,
    local_date              TEXT NOT NULL,
    planning_note           TEXT,
    reflection              TEXT,
    -- Optional and user-chosen; never inferred (PRD §7.3).
    energy                  TEXT CHECK (energy IN ('low', 'medium', 'high')),
    -- "Not today" on the reflection prompt, so it isn't shown again that day.
    reflection_dismissed_at TEXT,
    created_at              TEXT NOT NULL,
    updated_at              TEXT NOT NULL,
    deleted_at              TEXT,
    device_id               TEXT NOT NULL,
    version                 INTEGER NOT NULL DEFAULT 1
);

CREATE UNIQUE INDEX daily_plans_one_per_day ON daily_plans (local_date) WHERE deleted_at IS NULL;

-- The day's priorities, in order. `carried_from_date` marks one brought over
-- from an earlier day; nothing records it as missed (FR-02.8).
CREATE TABLE daily_plan_items (
    id                TEXT PRIMARY KEY,
    plan_id           TEXT NOT NULL REFERENCES daily_plans (id),
    task_id           TEXT NOT NULL REFERENCES tasks (id),
    position          INTEGER NOT NULL,
    carried_from_date TEXT,
    created_at        TEXT NOT NULL,
    updated_at        TEXT NOT NULL,
    deleted_at        TEXT,
    device_id         TEXT NOT NULL,
    version           INTEGER NOT NULL DEFAULT 1
);

CREATE UNIQUE INDEX daily_plan_items_unique ON daily_plan_items (plan_id, task_id)
    WHERE deleted_at IS NULL;
CREATE INDEX daily_plan_items_task ON daily_plan_items (task_id);

-- A reminder fires once at `fire_at` (UTC), even if Chitta was closed then:
-- it fires at the next start instead.
CREATE TABLE reminders (
    id           TEXT PRIMARY KEY,
    target_type  TEXT CHECK (target_type IN ('task')),
    target_id    TEXT,
    title        TEXT NOT NULL,
    fire_at      TEXT NOT NULL,
    delivered_at TEXT,
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL,
    deleted_at   TEXT,
    device_id    TEXT NOT NULL,
    version      INTEGER NOT NULL DEFAULT 1,
    CHECK ((target_type IS NULL) = (target_id IS NULL))
);

CREATE INDEX reminders_pending ON reminders (fire_at) WHERE delivered_at IS NULL AND deleted_at IS NULL;
CREATE INDEX reminders_target ON reminders (target_type, target_id);

CREATE TRIGGER daily_plans_log_insert AFTER INSERT ON daily_plans BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('daily_plan', NEW.id, 'insert', NEW.version, NEW.updated_at);
END;
CREATE TRIGGER daily_plans_log_update AFTER UPDATE ON daily_plans BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('daily_plan', NEW.id,
        CASE WHEN NEW.deleted_at IS NOT NULL AND OLD.deleted_at IS NULL THEN 'delete' ELSE 'update' END, NEW.version, NEW.updated_at);
END;

CREATE TRIGGER daily_plan_items_log_insert AFTER INSERT ON daily_plan_items BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('daily_plan_item', NEW.id, 'insert', NEW.version, NEW.updated_at);
END;
CREATE TRIGGER daily_plan_items_log_update AFTER UPDATE ON daily_plan_items BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('daily_plan_item', NEW.id,
        CASE WHEN NEW.deleted_at IS NOT NULL AND OLD.deleted_at IS NULL THEN 'delete' ELSE 'update' END, NEW.version, NEW.updated_at);
END;

CREATE TRIGGER reminders_log_insert AFTER INSERT ON reminders BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('reminder', NEW.id, 'insert', NEW.version, NEW.updated_at);
END;
CREATE TRIGGER reminders_log_update AFTER UPDATE ON reminders BEGIN
    INSERT INTO change_log (entity, entity_id, op, version, at) VALUES ('reminder', NEW.id,
        CASE WHEN NEW.deleted_at IS NOT NULL AND OLD.deleted_at IS NULL THEN 'delete' ELSE 'update' END, NEW.version, NEW.updated_at);
END;

-- Planning notes and reflections are searchable, titled by their date.
CREATE TRIGGER daily_plans_search_insert AFTER INSERT ON daily_plans
    WHEN NEW.deleted_at IS NULL AND coalesce(NEW.planning_note, NEW.reflection) IS NOT NULL BEGIN
    INSERT INTO search_index (entity, entity_id, title, body)
    VALUES ('plan', NEW.id, NEW.local_date, concat_ws(char(10), NEW.planning_note, NEW.reflection));
END;
CREATE TRIGGER daily_plans_search_update AFTER UPDATE ON daily_plans BEGIN
    DELETE FROM search_index WHERE entity = 'plan' AND entity_id = OLD.id;
    INSERT INTO search_index (entity, entity_id, title, body)
    SELECT 'plan', NEW.id, NEW.local_date, concat_ws(char(10), NEW.planning_note, NEW.reflection)
    WHERE NEW.deleted_at IS NULL AND coalesce(NEW.planning_note, NEW.reflection) IS NOT NULL;
END;
