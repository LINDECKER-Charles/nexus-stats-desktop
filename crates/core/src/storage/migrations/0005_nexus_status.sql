-- No observation yet on upgraded profiles. A missing value never implies a ban.
ALTER TABLE account ADD COLUMN nexus_status TEXT
    CHECK (nexus_status IN ('banned', 'deleted', 'notBanned'));
