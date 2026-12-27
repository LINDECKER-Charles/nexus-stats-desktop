-- Figures typed by the user: posts under the mods, videos about them and the accounts that publish
-- these videos.

CREATE TABLE social_accounts (
    id       INTEGER PRIMARY KEY AUTOINCREMENT,
    platform TEXT    NOT NULL CHECK (platform IN ('youtube', 'tiktok', 'instagram')),
    url      TEXT    NOT NULL UNIQUE,
    name     TEXT    NOT NULL
) STRICT;

CREATE TABLE social_account_stats (
    account_id INTEGER NOT NULL REFERENCES social_accounts (id) ON DELETE CASCADE,
    day        TEXT    NOT NULL,
    followers  INTEGER NOT NULL,
    PRIMARY KEY (account_id, day)
) STRICT, WITHOUT ROWID;

CREATE TABLE videos (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    platform      TEXT    NOT NULL CHECK (platform IN ('youtube', 'tiktok', 'instagram')),
    -- Identifier in the canonical link, so that two forms of a link are one video.
    external_id   TEXT    NOT NULL,
    url           TEXT    NOT NULL,
    title         TEXT    NOT NULL,
    thumbnail_url TEXT,
    published_on  TEXT,
    account_id    INTEGER REFERENCES social_accounts (id) ON DELETE SET NULL,
    UNIQUE (platform, external_id)
) STRICT;

CREATE INDEX videos_by_account ON videos (account_id);

CREATE TABLE video_mods (
    video_id INTEGER NOT NULL REFERENCES videos (id) ON DELETE CASCADE,
    mod_uid  TEXT    NOT NULL REFERENCES mods (uid) ON DELETE CASCADE,
    PRIMARY KEY (video_id, mod_uid)
) STRICT, WITHOUT ROWID;

CREATE INDEX video_mods_by_mod ON video_mods (mod_uid);

-- One row per local day, holding the last values given that day. NULL is unknown.
CREATE TABLE video_stats (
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
