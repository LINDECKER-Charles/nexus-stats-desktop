use jiff::civil::Date;
use rusqlite::{Connection, named_params};

use super::convert::{optional_day, to_db};
use crate::error::CoreResult;

/// Downloads gained during one local day, and the day they are counted from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DownloadGain {
    pub gained: i64,
    /// `None` on the first observation of the mod.
    pub baseline_day: Option<Date>,
}

/// Counters seen now, next to the downloads seen by the previous observation of the same mod.
#[derive(Debug, Clone, Copy)]
pub struct CounterObservation {
    pub day: Date,
    pub previous_downloads: Option<u64>,
    pub downloads: u64,
    pub endorsements: u32,
}

/// Records the counters of a mod in the row of the day.
///
/// The opening value moves only when the day was left for another one and came back, which a change
/// of time zone or of system clock can do. Downloads counted on the other day are then skipped.
pub fn observe(
    conn: &Connection,
    mod_uid: &str,
    seen: CounterObservation,
) -> CoreResult<DownloadGain> {
    let baseline_day: Option<String> = conn
        .prepare_cached("SELECT MAX(day) FROM daily_stats WHERE mod_uid = ?1 AND day < ?2")?
        .query_row((mod_uid, seen.day.to_string()), |row| row.get(0))?;
    let gain = conn
        .prepare_cached(
            "INSERT INTO daily_stats (mod_uid, day, baseline_day, downloads_open, downloads_close,
                                      endorsements_close)
             VALUES (:mod_uid, :day, :baseline_day, :previous, :downloads, :endorsements)
             ON CONFLICT (mod_uid, day) DO UPDATE
             SET downloads_open = downloads_open + excluded.downloads_open - downloads_close,
                 downloads_close = excluded.downloads_close,
                 endorsements_close = excluded.endorsements_close
             RETURNING downloads_close - downloads_open AS gained, baseline_day",
        )?
        .query_row(
            named_params! {
                ":mod_uid": mod_uid,
                ":day": seen.day.to_string(),
                ":baseline_day": baseline_day,
                ":previous": to_db(seen.previous_downloads.unwrap_or(seen.downloads)),
                ":downloads": to_db(seen.downloads),
                ":endorsements": seen.endorsements,
            },
            |row| {
                Ok(DownloadGain {
                    gained: row.get("gained")?,
                    baseline_day: optional_day(row, "baseline_day")?,
                })
            },
        )?;
    Ok(gain)
}
