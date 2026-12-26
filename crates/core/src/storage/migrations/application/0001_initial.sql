-- What the application knows beyond the statistics of a profile, which have a database each.

-- In the order they were added.
CREATE TABLE profiles (
    position  INTEGER PRIMARY KEY AUTOINCREMENT,
    member_id INTEGER NOT NULL UNIQUE,
    -- Identity last seen. Names the profile even when its own database cannot be read.
    account   TEXT    NOT NULL,
    active    INTEGER NOT NULL
) STRICT;

CREATE UNIQUE INDEX active_profile ON profiles (active) WHERE active = 1;

-- Members whose files must disappear: profile removed, or whose addition was never completed.
CREATE TABLE erasures (
    member_id INTEGER PRIMARY KEY
) STRICT;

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
