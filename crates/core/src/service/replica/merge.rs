use std::collections::HashSet;

use rusqlite::{Connection, params};

use super::{News, Snapshot, require};
use crate::domain::Account;
use crate::error::CoreResult;
use crate::storage::{account, convert};

pub(super) fn apply(conn: &Connection, incoming: &Snapshot) -> CoreResult<Account> {
    let local = account::require(conn)?;
    require(local.account.member_id == incoming.account.member_id)?;
    let first = local.first_sync_at.map(jiff::Timestamp::as_second);
    let last = local.last_sync_at.map(jiff::Timestamp::as_second);
    let newer = incoming.last_sync_at > last;
    let earlier = incoming.first_sync_at < first;
    if newer {
        account::update_profile(conn, &incoming.account)?;
    } else if incoming.last_sync_at == last
        && local.account.nexus_status.is_none()
        && let Some(status) = incoming.account.nexus_status
    {
        // A pre-upgrade replica may have the same timestamp and no status yet.
        conn.execute("UPDATE account SET nexus_status = ?1", [status])?;
    }
    conn.execute(
        "UPDATE account SET first_sync_at = ?1, last_sync_at = ?2,
          monthly_complete = monthly_complete OR ?3",
        (
            first.into_iter().chain(incoming.first_sync_at).min(),
            last.max(incoming.last_sync_at),
            incoming.monthly_complete,
        ),
    )?;
    mods(conn, incoming, newer)?;
    totals(conn, incoming, newer)?;
    days(conn, incoming, newer, earlier)?;
    endorsements(conn, incoming)?;
    activity(conn, incoming, last)?;
    Ok(account::require(conn)?.account)
}

fn mods(conn: &Connection, incoming: &Snapshot, newer: bool) -> CoreResult<()> {
    let mut store = conn.prepare_cached(
        "INSERT INTO mods (uid, name, game_name, url, thumbnail_url, category, version, adult_content,
            created_at, updated_at, downloads, endorsements, archived_on,
            endorsements_synced_count, endorsements_covered_from)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15)
         ON CONFLICT (uid) DO UPDATE SET
            name=excluded.name, game_name=excluded.game_name, url=excluded.url,
            thumbnail_url=excluded.thumbnail_url, category=excluded.category,
            version=excluded.version, adult_content=excluded.adult_content,
            created_at=excluded.created_at, updated_at=excluded.updated_at,
            downloads=excluded.downloads, endorsements=excluded.endorsements,
            archived_on=excluded.archived_on
         WHERE ?16")?;
    for m in &incoming.mods {
        store.execute(params![
            m.uid,
            m.name,
            m.game_name,
            m.url,
            m.thumbnail_url,
            m.category,
            m.version,
            m.adult_content,
            m.created_at,
            m.updated_at,
            convert::to_db(m.downloads),
            m.endorsements,
            m.archived_on,
            m.endorsements_synced_count,
            m.endorsements_covered_from,
            newer
        ])?;
    }
    coverage(conn, incoming, newer)
}

fn coverage(conn: &Connection, incoming: &Snapshot, newer: bool) -> CoreResult<()> {
    // A null boundary after a successful reading means the whole history is known.
    let mut update = conn.prepare_cached(
        "UPDATE mods SET
            endorsements_covered_from = CASE WHEN endorsements_synced_count IS NULL THEN ?3
                ELSE MIN(endorsements_covered_from, ?3) END,
            endorsements_synced_count = CASE WHEN ?4 OR endorsements_synced_count IS NULL
                THEN ?2 ELSE endorsements_synced_count END
         WHERE uid = ?1 AND ?2 IS NOT NULL",
    )?;
    for m in &incoming.mods {
        update.execute((
            &m.uid,
            m.endorsements_synced_count,
            m.endorsements_covered_from,
            newer,
        ))?;
    }
    Ok(())
}

fn totals(conn: &Connection, incoming: &Snapshot, newer: bool) -> CoreResult<()> {
    let mut daily = conn.prepare_cached(
        "INSERT INTO account_stats (day, unique_downloads, kudos, profile_views)
         VALUES (?1,?2,?3,?4) ON CONFLICT (day) DO UPDATE SET
            unique_downloads=excluded.unique_downloads, kudos=excluded.kudos,
            profile_views=excluded.profile_views WHERE ?5",
    )?;
    for row in &incoming.account_stats {
        daily.execute((
            &row.day,
            convert::to_db(row.unique_downloads),
            row.kudos,
            row.profile_views,
            newer,
        ))?;
    }
    let mut monthly = conn.prepare_cached(
        "INSERT INTO monthly_downloads (year, month, downloads, unique_downloads)
         VALUES (?1,?2,?3,?4) ON CONFLICT (year,month) DO UPDATE SET
            downloads=excluded.downloads, unique_downloads=excluded.unique_downloads WHERE ?5",
    )?;
    for row in &incoming.monthly_downloads {
        monthly.execute((
            row.year,
            row.month,
            convert::to_db(row.downloads),
            convert::to_db(row.unique_downloads),
            newer,
        ))?;
    }
    Ok(())
}

fn days(conn: &Connection, incoming: &Snapshot, newer: bool, earlier: bool) -> CoreResult<()> {
    let mut store = conn.prepare_cached(
        "INSERT INTO daily_stats (mod_uid, day, baseline_day, downloads_open, downloads_close,
            endorsements_close) VALUES (?1,?2,?3,?4,?5,?6)
         ON CONFLICT (mod_uid,day) DO UPDATE SET
            downloads_open=CASE WHEN (?8 AND baseline_day IS NULL AND excluded.baseline_day IS NULL)
                OR (?7 AND baseline_day=excluded.baseline_day)
                THEN excluded.downloads_open ELSE downloads_open END,
            downloads_close=CASE WHEN ?7 THEN excluded.downloads_close ELSE downloads_close END,
            endorsements_close=CASE WHEN ?7 THEN excluded.endorsements_close ELSE endorsements_close END")?;
    for row in &incoming.daily_stats {
        store.execute((
            &row.mod_uid,
            &row.day,
            &row.baseline_day,
            row.downloads_open,
            convert::to_db(row.downloads_close),
            row.endorsements_close,
            newer,
            earlier,
        ))?;
    }
    // A day recovered inside a gap now supplies the opening value of the next day.
    // Keep adjustments made when a clock or time zone changed on an already contiguous series.
    conn.execute_batch(
        "WITH series AS (
            SELECT mod_uid, day, lag(day) OVER w AS prior, lag(downloads_close) OVER w AS opening
            FROM daily_stats WINDOW w AS (PARTITION BY mod_uid ORDER BY day)
         ) UPDATE daily_stats AS d SET baseline_day=s.prior, downloads_open=s.opening
           FROM series AS s WHERE d.mod_uid=s.mod_uid AND d.day=s.day
             AND s.prior IS NOT NULL AND (d.baseline_day IS NULL OR d.baseline_day < s.prior)",
    )?;
    Ok(())
}

fn endorsements(conn: &Connection, incoming: &Snapshot) -> CoreResult<()> {
    let mut store = conn.prepare_cached(
        "INSERT INTO endorsements (mod_uid, member_id, member_name, member_avatar_url, endorsed_at)
         VALUES (?1,?2,?3,?4,?5) ON CONFLICT (mod_uid,member_id) DO UPDATE SET
            member_name=excluded.member_name, member_avatar_url=excluded.member_avatar_url,
            endorsed_at=excluded.endorsed_at WHERE excluded.endorsed_at > endorsed_at",
    )?;
    for row in &incoming.endorsements {
        store.execute((
            &row.mod_uid,
            row.member_id,
            &row.member_name,
            &row.member_avatar_url,
            row.endorsed_at,
        ))?;
    }
    Ok(())
}

fn activity(conn: &Connection, incoming: &Snapshot, last: Option<i64>) -> CoreResult<()> {
    // An index on the time alone cannot bound the cost of many events in the same second.
    let known: HashSet<(String, i64, String)> = conn
        .prepare_cached(
            "SELECT mod_uid, occurred_at, kind FROM activity
         WHERE category IN ('mod', 'endorsement') AND video_id IS NULL",
        )?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut insert = conn.prepare_cached(
        "INSERT INTO activity (mod_uid, occurred_at, category, kind, read)
         VALUES (?1,?2,?3,?4,?5)",
    )?;
    for event in &incoming.activity {
        let key = (
            event.mod_uid.clone(),
            event.occurred_at,
            convert::to_json(&event.kind)?,
        );
        if known.contains(&key) {
            continue;
        }
        let category = match event.kind {
            News::Endorsement { .. } => "endorsement",
            News::ModPublished {} | News::ModUpdated { .. } => "mod",
        };
        // Never acknowledge another PC's alerts just because this profile is new here.
        // Paired imports will apply the separate read receipts after this transaction.
        let read = !incoming.has_receipts && last.is_none_or(|t| event.occurred_at <= t);
        insert.execute((key.0, key.1, category, key.2, read))?;
    }
    Ok(())
}
