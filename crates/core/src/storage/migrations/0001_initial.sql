-- Instants are UTC epoch seconds, days are local calendar days written YYYY-MM-DD.

-- Holds one row at most. The identifier is never reused, so a synchronisation can tell that the
-- account it started with was replaced or erased meanwhile.
CREATE TABLE account (
    tracking_id      INTEGER PRIMARY KEY AUTOINCREMENT,
    member_id        INTEGER NOT NULL,
    name             TEXT    NOT NULL,
    avatar_url       TEXT    NOT NULL,
    profile_url      TEXT    NOT NULL,
    public_mod_count INTEGER NOT NULL,
    unique_downloads INTEGER NOT NULL,
    kudos            INTEGER NOT NULL,
    profile_views    INTEGER NOT NULL,
    first_sync_at    INTEGER,
    last_sync_at     INTEGER,
    last_digest_day  TEXT
) STRICT;

CREATE TABLE mods (
    uid                       TEXT    PRIMARY KEY,
    name                      TEXT    NOT NULL,
    game_name                 TEXT    NOT NULL,
    url                       TEXT    NOT NULL,
    thumbnail_url             TEXT,
    category                  TEXT,
    version                   TEXT    NOT NULL,
    adult_content             INTEGER NOT NULL,
    created_at                INTEGER NOT NULL,
    updated_at                INTEGER NOT NULL,
    downloads                 INTEGER NOT NULL,
    endorsements              INTEGER NOT NULL,
    -- Day the mod left the public list. NULL while it is visible.
    archived_on               TEXT,
    endorsements_cursor       TEXT,
    -- Endorsement counter at the last successful fetch. NULL until the first one.
    endorsements_synced_count INTEGER,
    -- NULL means every endorsement is known, provided a fetch succeeded.
    endorsements_covered_from INTEGER
) STRICT;

CREATE TABLE daily_stats (
    mod_uid            TEXT    NOT NULL REFERENCES mods (uid) ON DELETE CASCADE,
    day                TEXT    NOT NULL,
    -- Day the opening value was observed. NULL on the first observation of the mod.
    baseline_day       TEXT,
    downloads_open     INTEGER NOT NULL,
    downloads_close    INTEGER NOT NULL,
    endorsements_close INTEGER NOT NULL,
    PRIMARY KEY (mod_uid, day)
) STRICT, WITHOUT ROWID;

CREATE INDEX daily_stats_by_day ON daily_stats (day);

CREATE TABLE endorsements (
    mod_uid           TEXT    NOT NULL REFERENCES mods (uid) ON DELETE CASCADE,
    member_id         INTEGER NOT NULL,
    member_name       TEXT    NOT NULL,
    member_avatar_url TEXT,
    endorsed_at       INTEGER NOT NULL,
    PRIMARY KEY (mod_uid, member_id)
) STRICT, WITHOUT ROWID;

CREATE INDEX endorsements_by_mod ON endorsements (mod_uid, endorsed_at);
CREATE INDEX endorsements_by_time ON endorsements (endorsed_at);

CREATE TABLE monthly_downloads (
    year             INTEGER NOT NULL,
    month            INTEGER NOT NULL,
    downloads        INTEGER NOT NULL,
    unique_downloads INTEGER NOT NULL,
    PRIMARY KEY (year, month)
) STRICT, WITHOUT ROWID;

CREATE TABLE activity (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    occurred_at INTEGER NOT NULL,
    read        INTEGER NOT NULL,
    mod_uid     TEXT    NOT NULL REFERENCES mods (uid) ON DELETE CASCADE,
    category    TEXT    NOT NULL CHECK (category IN ('endorsement', 'mod', 'alert')),
    kind        TEXT    NOT NULL
) STRICT;

CREATE INDEX activity_by_time ON activity (occurred_at, id);
CREATE INDEX activity_unread ON activity (id) WHERE read = 0;

CREATE TABLE alert_rules (
    id      INTEGER PRIMARY KEY AUTOINCREMENT,
    mod_uid TEXT REFERENCES mods (uid) ON DELETE CASCADE,
    trigger TEXT    NOT NULL,
    enabled INTEGER NOT NULL
) STRICT;

CREATE TABLE alert_firings (
    rule_id INTEGER NOT NULL REFERENCES alert_rules (id) ON DELETE CASCADE,
    mod_uid TEXT    NOT NULL REFERENCES mods (uid) ON DELETE CASCADE,
    key     TEXT    NOT NULL,
    PRIMARY KEY (rule_id, mod_uid, key)
) STRICT, WITHOUT ROWID;

CREATE TABLE settings (
    id                    INTEGER PRIMARY KEY CHECK (id = 1),
    language              TEXT    NOT NULL,
    sync_interval_minutes INTEGER NOT NULL,
    notifications_enabled INTEGER NOT NULL,
    daily_digest_enabled  INTEGER NOT NULL,
    daily_digest_time     TEXT    NOT NULL,
    launch_at_startup     INTEGER NOT NULL,
    close_to_tray         INTEGER NOT NULL
) STRICT;
