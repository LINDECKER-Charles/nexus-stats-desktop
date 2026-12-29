use std::cmp::Reverse;

use jiff::civil::Date;
use rusqlite::{Connection, Row, named_params};

use super::{account_gains, platform_days, posts};
use crate::clock::Clock;
use crate::days;
use crate::domain::{DailySummary, DayTotals, ModDayStats};
use crate::error::{CoreError, CoreResult};
use crate::storage::convert::{count, optional_day};
use crate::storage::mods::reference_from_row;

/// Summary of any day between the first observation and today.
pub fn of_day(conn: &Connection, clock: &dyn Clock, day: Date) -> CoreResult<DailySummary> {
    let bounds = Bounds::load(conn, clock.today())?;
    if day < bounds.first || day > bounds.last {
        return Err(CoreError::InvalidInput(format!(
            "{day} is not between {} and {}",
            bounds.first, bounds.last
        )));
    }
    build(conn, clock, day, &bounds)
}

/// Never fails for lack of data: before the first synchronisation the summary is empty.
pub fn of_today(conn: &Connection, clock: &dyn Clock) -> CoreResult<DailySummary> {
    let today = clock.today();
    build(conn, clock, today, &Bounds::load(conn, today)?)
}

/// `None` when the application did not run yesterday.
pub fn of_yesterday(conn: &Connection, clock: &dyn Clock) -> CoreResult<Option<DailySummary>> {
    let yesterday = days::previous(clock.today());
    if is_observed(conn, yesterday)? {
        of_day(conn, clock, yesterday).map(Some)
    } else {
        Ok(None)
    }
}

/// Days that can be browsed.
struct Bounds {
    first: Date,
    last: Date,
}

impl Bounds {
    fn load(conn: &Connection, today: Date) -> CoreResult<Self> {
        let first = conn
            .prepare_cached(
                "SELECT MIN(day) AS day FROM (
                SELECT MIN(day) AS day FROM daily_stats
                UNION ALL SELECT (SELECT MIN(day) FROM video_stats WHERE video_id = v.id)
                    FROM videos v WHERE v.followed
                UNION ALL SELECT (SELECT MIN(day) FROM video_gains WHERE video_id = v.id)
                    FROM videos v WHERE v.followed
            )",
            )?
            .query_row([], |row| optional_day(row, "day"))?;
        Ok(Self {
            // The clock can step back before the first observation.
            first: first.map_or(today, |first| first.min(today)),
            last: today,
        })
    }
}

fn build(
    conn: &Connection,
    clock: &dyn Clock,
    day: Date,
    bounds: &Bounds,
) -> CoreResult<DailySummary> {
    let mut mods = stats_of(conn, clock, day)?;
    mods.sort_by_cached_key(|stats| {
        (
            Reverse(is_active(stats)),
            Reverse(stats.downloads_gained),
            Reverse(stats.endorsements_gained),
            Reverse(stats.downloads_total),
            stats.reference.name.clone(),
        )
    });
    let eve = days::previous(day);
    let previous_totals = if is_observed(conn, eve)? {
        Some(totals(&stats_of(conn, clock, eve)?))
    } else {
        None
    };
    let account_gains = account_gains::by_day(conn, eve, day)?;
    Ok(DailySummary {
        day,
        observed: is_observed(conn, day)?,
        downloads_since: days::gap_before(day, latest_baseline(conn, day)?),
        totals: totals(&mods),
        previous_totals,
        account_gains: account_gains.get(&day).copied(),
        previous_account_gains: account_gains.get(&eve).copied(),
        posts: posts::of_day(conn, day, &mods)?,
        platforms: platform_days::of_day(conn, day)?,
        videos: platform_days::videos_on(conn, clock, day)?,
        mods,
        first_day: bounds.first,
        last_day: bounds.last,
    })
}

fn totals(mods: &[ModDayStats]) -> DayTotals {
    mods.iter()
        .fold(DayTotals::default(), |totals, stats| DayTotals {
            downloads: totals.downloads + stats.downloads_gained,
            endorsements: totals.endorsements + stats.endorsements_gained,
            active_mods: totals.active_mods + u32::from(is_active(stats)),
        })
}

fn is_active(stats: &ModDayStats) -> bool {
    stats.downloads_gained > 0 || stats.endorsements_gained > 0
}

fn is_observed(conn: &Connection, day: Date) -> CoreResult<bool> {
    Ok(conn
        .prepare_cached("SELECT EXISTS (SELECT 1 FROM daily_stats WHERE day = ?1)")?
        .query_row([day.to_string()], |row| row.get(0))?)
}

/// Last day the application ran before `day`. A single mod back from a long absence does not make
/// the whole day look like a catch-up, hence the most recent baseline.
fn latest_baseline(conn: &Connection, day: Date) -> CoreResult<Option<Date>> {
    Ok(conn
        .prepare_cached("SELECT MAX(baseline_day) AS day FROM daily_stats WHERE day = ?1")?
        .query_row([day.to_string()], |row| optional_day(row, "day"))?)
}

/// Mods that were public and existed that day. The counters fall back on the closest observation
/// when that day has none.
fn stats_of(conn: &Connection, clock: &dyn Clock, day: Date) -> CoreResult<Vec<ModDayStats>> {
    let bounds = clock.bounds_of(day);
    let mut statement = conn.prepare_cached(
        "SELECT m.uid, m.name, m.game_name, m.url, m.thumbnail_url, m.adult_content,
                COALESCE(today.downloads_close - today.downloads_open, 0) AS downloads_gained,
                (SELECT COUNT(*) FROM endorsements
                 WHERE mod_uid = m.uid AND endorsed_at >= :start AND endorsed_at < :end)
                    AS endorsements_gained,
                COALESCE(
                    (SELECT downloads_close FROM daily_stats
                     WHERE mod_uid = m.uid AND day <= :day ORDER BY day DESC LIMIT 1),
                    (SELECT downloads_open FROM daily_stats
                     WHERE mod_uid = m.uid ORDER BY day LIMIT 1),
                    m.downloads) AS downloads_total,
                COALESCE(
                    (SELECT endorsements_close FROM daily_stats
                     WHERE mod_uid = m.uid AND day <= :day ORDER BY day DESC LIMIT 1),
                    (SELECT endorsements_close FROM daily_stats
                     WHERE mod_uid = m.uid ORDER BY day LIMIT 1),
                    m.endorsements) AS endorsements_total
         FROM mods m
         LEFT JOIN daily_stats today ON today.mod_uid = m.uid AND today.day = :day
         WHERE (m.archived_on IS NULL OR m.archived_on > :day)
           AND (m.created_at < :end OR today.day IS NOT NULL)",
    )?;
    let rows = statement.query_map(
        named_params! {
            ":day": day.to_string(),
            ":start": bounds.start.as_second(),
            ":end": bounds.end.as_second(),
        },
        stats_from_row,
    )?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn stats_from_row(row: &Row<'_>) -> rusqlite::Result<ModDayStats> {
    Ok(ModDayStats {
        reference: reference_from_row(row)?,
        downloads_gained: row.get("downloads_gained")?,
        endorsements_gained: row.get("endorsements_gained")?,
        downloads_total: count(row, "downloads_total")?,
        endorsements_total: row.get("endorsements_total")?,
    })
}
