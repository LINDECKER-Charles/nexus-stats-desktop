-- Counters of the account, which Nexus Mods publishes without any history. One row per local day,
-- holding the last values seen that day.
CREATE TABLE account_stats (
    day              TEXT    PRIMARY KEY,
    unique_downloads INTEGER NOT NULL,
    kudos            INTEGER NOT NULL,
    profile_views    INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

-- Set once the oldest month was read.
ALTER TABLE account ADD COLUMN monthly_complete INTEGER NOT NULL DEFAULT 0;

-- Position from which older endorsements remain to be read. NULL starts from the latest one, which
-- costs a few requests and loses nothing.
ALTER TABLE mods ADD COLUMN endorsements_history_cursor TEXT;

-- Times in a row that Nexus Mods refused to go further back.
ALTER TABLE mods ADD COLUMN endorsements_history_refusals INTEGER NOT NULL DEFAULT 0;

CREATE INDEX activity_of_mods ON activity (occurred_at) WHERE category = 'mod';
