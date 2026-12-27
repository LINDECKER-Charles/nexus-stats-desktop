-- Videos read on the platforms where the author publishes them, and posts typed by the user.

-- Holds one row at most per platform. The access itself is in the credential store of the system.
CREATE TABLE channels (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    platform      TEXT    NOT NULL UNIQUE CHECK (platform IN ('youtube', 'instagram', 'tiktok')),
    external_id   TEXT    NOT NULL,
    name          TEXT    NOT NULL,
    url           TEXT    NOT NULL,
    -- Last time the platform accepted the access: what was read is erased 30 days later.
    authorized_at INTEGER NOT NULL,
    last_read_at  INTEGER,
    -- Failure of the latest reading, as JSON. NULL after a success.
    last_error    TEXT
) STRICT;

-- One row per local day, as for the videos: NULL is a number that the author hides.
CREATE TABLE channel_stats (
    channel_id INTEGER NOT NULL REFERENCES channels (id) ON DELETE CASCADE,
    day        TEXT    NOT NULL,
    followers  INTEGER,
    PRIMARY KEY (channel_id, day)
) STRICT, WITHOUT ROWID;

-- Every video of the channels, followed or not.
CREATE TABLE videos (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    channel_id    INTEGER NOT NULL REFERENCES channels (id) ON DELETE CASCADE,
    external_id   TEXT    NOT NULL,
    url           TEXT    NOT NULL,
    title         TEXT    NOT NULL,
    description   TEXT    NOT NULL,
    thumbnail_url TEXT,
    visibility    TEXT    NOT NULL CHECK (visibility IN ('public', 'unlisted', 'private')),
    published_at  INTEGER NOT NULL,
    followed      INTEGER NOT NULL DEFAULT 0,
    -- Last day whose gains were asked to the platform. NULL until then.
    gains_until   TEXT,
    -- Day the platform stopped listing it. NULL while it does.
    missing_since TEXT,
    UNIQUE (channel_id, external_id)
) STRICT;

CREATE TABLE video_mods (
    video_id INTEGER NOT NULL REFERENCES videos (id) ON DELETE CASCADE,
    mod_uid  TEXT    NOT NULL REFERENCES mods (uid) ON DELETE CASCADE,
    PRIMARY KEY (video_id, mod_uid)
) STRICT, WITHOUT ROWID;

CREATE INDEX video_mods_by_mod ON video_mods (mod_uid);

-- One row per local day, holding the last values read that day. NULL is unknown.
CREATE TABLE video_stats (
    video_id INTEGER NOT NULL REFERENCES videos (id) ON DELETE CASCADE,
    day      TEXT    NOT NULL,
    views    INTEGER,
    likes    INTEGER,
    comments INTEGER,
    PRIMARY KEY (video_id, day)
) STRICT, WITHOUT ROWID;

-- What the platform itself says of a day, never computed here.
CREATE TABLE video_gains (
    video_id INTEGER NOT NULL REFERENCES videos (id) ON DELETE CASCADE,
    day      TEXT    NOT NULL,
    views    INTEGER,
    likes    INTEGER,
    comments INTEGER,
    PRIMARY KEY (video_id, day)
) STRICT, WITHOUT ROWID;

-- Apart from daily_stats, whose rows only exist for days with a synchronisation.
CREATE TABLE mod_posts (
    mod_uid TEXT    NOT NULL REFERENCES mods (uid) ON DELETE CASCADE,
    day     TEXT    NOT NULL,
    posts   INTEGER NOT NULL,
    PRIMARY KEY (mod_uid, day)
) STRICT, WITHOUT ROWID;

-- An event is about a mod or about a video.
CREATE TABLE activity_with_videos (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    occurred_at INTEGER NOT NULL,
    read        INTEGER NOT NULL,
    mod_uid     TEXT    REFERENCES mods (uid) ON DELETE CASCADE,
    video_id    INTEGER REFERENCES videos (id) ON DELETE CASCADE,
    category    TEXT    NOT NULL CHECK (category IN ('endorsement', 'mod', 'alert', 'video')),
    kind        TEXT    NOT NULL,
    CHECK ((mod_uid IS NULL) <> (video_id IS NULL))
) STRICT;

INSERT INTO activity_with_videos (id, occurred_at, read, mod_uid, category, kind)
SELECT id, occurred_at, read, mod_uid, category, kind FROM activity;

DROP TABLE activity;
ALTER TABLE activity_with_videos RENAME TO activity;

CREATE INDEX activity_by_time ON activity (occurred_at, id);
CREATE INDEX activity_unread ON activity (id) WHERE read = 0;
CREATE INDEX activity_of_mods ON activity (occurred_at) WHERE category = 'mod';
-- Erasing a video looks for its events: without it, a whole channel would scan the feed once per video.
CREATE INDEX activity_by_video ON activity (video_id) WHERE video_id IS NOT NULL;

CREATE TABLE video_alert_firings (
    rule_id  INTEGER NOT NULL REFERENCES alert_rules (id) ON DELETE CASCADE,
    video_id INTEGER NOT NULL REFERENCES videos (id) ON DELETE CASCADE,
    key      TEXT    NOT NULL,
    PRIMARY KEY (rule_id, video_id, key)
) STRICT, WITHOUT ROWID;

CREATE INDEX video_alert_firings_by_video ON video_alert_firings (video_id);

-- Existing profiles get the rules that a new one starts with.
INSERT INTO alert_rules (mod_uid, trigger, enabled)
SELECT NULL, trigger, 1
FROM (SELECT '{"type":"videoActivity","counter":"likes"}' AS trigger
      UNION ALL SELECT '{"type":"videoActivity","counter":"comments"}')
WHERE EXISTS (SELECT 1 FROM account);
