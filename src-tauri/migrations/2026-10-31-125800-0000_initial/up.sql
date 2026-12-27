CREATE TABLE
    quests (
        uuid TEXT NOT NULL PRIMARY KEY,
        plan_id TEXT NOT NULL,
        created_at_ms BIGINT NOT NULL DEFAULT (
            CAST(strftime ('%s', 'now') AS INTEGER) * 1000 + CAST(substr (strftime ('%f', 'now'), 4) AS INTEGER)
        ),
        updated_at_ms BIGINT NOT NULL DEFAULT (
            CAST(strftime ('%s', 'now') AS INTEGER) * 1000 + CAST(substr (strftime ('%f', 'now'), 4) AS INTEGER)
        )
    );

CREATE INDEX idx_quests_plan ON quests (plan_id);

CREATE TRIGGER trg_quests_updated_at AFTER
UPDATE OF plan_id ON quests FOR EACH ROW WHEN NEW.updated_at_ms = OLD.updated_at_ms BEGIN
UPDATE quests
SET
    updated_at_ms = CAST(strftime ('%s', 'now') AS INTEGER) * 1000 + CAST(substr (strftime ('%f', 'now'), 4) AS INTEGER)
WHERE
    uuid = NEW.uuid;

END;

CREATE TABLE
    quest_states (
        uuid TEXT NOT NULL PRIMARY KEY,
        quest_uuid TEXT NOT NULL REFERENCES quests (uuid) ON DELETE CASCADE,
        internal TEXT NOT NULL DEFAULT '{}',
        fields TEXT NOT NULL DEFAULT '[]',
        starts_at_ms BIGINT,
        starts_at_tz TEXT,
        ends_at_ms BIGINT,
        ends_at_tz TEXT,
        created_at_ms BIGINT NOT NULL DEFAULT (
            CAST(strftime ('%s', 'now') AS INTEGER) * 1000 + CAST(substr (strftime ('%f', 'now'), 4) AS INTEGER)
        ),
        updated_at_ms BIGINT NOT NULL DEFAULT (
            CAST(strftime ('%s', 'now') AS INTEGER) * 1000 + CAST(substr (strftime ('%f', 'now'), 4) AS INTEGER)
        )
    );

CREATE INDEX idx_states_quest ON quest_states (quest_uuid, starts_at_ms, ends_at_ms);

CREATE TRIGGER trg_states_updated_at AFTER
UPDATE OF quest_uuid,
internal,
fields,
starts_at_ms,
starts_at_tz,
ends_at_ms,
ends_at_tz ON quest_states FOR EACH ROW WHEN NEW.updated_at_ms = OLD.updated_at_ms BEGIN
UPDATE quest_states
SET
    updated_at_ms = CAST(strftime ('%s', 'now') AS INTEGER) * 1000 + CAST(substr (strftime ('%f', 'now'), 4) AS INTEGER)
WHERE
    uuid = NEW.uuid;

END;

CREATE TABLE
    records (
        uuid TEXT NOT NULL PRIMARY KEY,
        state_uuid TEXT NOT NULL REFERENCES quest_states (uuid) ON DELETE CASCADE,
        field_id TEXT NOT NULL,
        author TEXT NOT NULL CHECK (author IN ('user', 'plan')),
        data TEXT NOT NULL,
        created_at_ms BIGINT NOT NULL DEFAULT (
            CAST(strftime ('%s', 'now') AS INTEGER) * 1000 + CAST(substr (strftime ('%f', 'now'), 4) AS INTEGER)
        )
    );

CREATE INDEX idx_records_latest ON records (state_uuid, field_id, created_at_ms DESC);

CREATE TABLE
    sessions (
        id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
        started_at_ms BIGINT NOT NULL DEFAULT (
            CAST(strftime ('%s', 'now') AS INTEGER) * 1000 + CAST(substr (strftime ('%f', 'now'), 4) AS INTEGER)
        )
    );