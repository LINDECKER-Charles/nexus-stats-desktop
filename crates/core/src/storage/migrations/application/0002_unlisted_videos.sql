-- Whether unlisted videos are read like public ones. Private ones never are.
ALTER TABLE settings ADD COLUMN follow_unlisted_videos INTEGER NOT NULL DEFAULT 1;
