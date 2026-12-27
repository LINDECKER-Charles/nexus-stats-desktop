//! Posts under the mods. The API does not give them: these are the numbers typed by the user.

use std::collections::HashMap;

use jiff::civil::Date;
use rusqlite::Connection;

use super::typed;
use crate::days;
use crate::domain::{ModDayStats, PostsDayPoint, PostsSummary, TypedCounter, TypedGain};
use crate::error::CoreResult;
use crate::storage::posts;

/// Latest number of every mod that has one, as known at the end of a day.
pub fn latest(conn: &Connection, day: Date) -> CoreResult<HashMap<String, TypedCounter>> {
    Ok(posts::latest(conn, day)?
        .into_iter()
        .filter_map(|(uid, readings)| Some((uid, typed::latest(readings.into_iter())?)))
        .collect())
}

/// One point per calendar day, oldest first.
pub fn history(
    conn: &Connection,
    mod_uid: &str,
    last: Date,
    length: i32,
) -> CoreResult<Vec<PostsDayPoint>> {
    let readings = posts::of_mod(conn, mod_uid, days::window_start(last, length), last)?;
    let gains: HashMap<Date, TypedGain> = readings
        .windows(2)
        .filter_map(|pair| match pair {
            [before, after] => Some((after.0, typed::gain_between(*before, *after))),
            _ => None,
        })
        .collect();
    Ok(days::window(last, length)
        .map(|day| PostsDayPoint {
            day,
            gain: gains.get(&day).copied(),
        })
        .collect())
}

/// `None` when none of these mods has a number yet.
pub fn of_day(
    conn: &Connection,
    day: Date,
    mods: &[ModDayStats],
) -> CoreResult<Option<PostsSummary>> {
    let latest = latest(conn, day)?;
    let counters = || mods.iter().map(|stats| latest.get(&stats.reference.uid));
    let total = typed::total(counters().map(|counter| counter.map(|it| it.value)));
    let gain = counters()
        .flatten()
        .filter(|counter| counter.day == day)
        .filter_map(|counter| counter.gain)
        .reduce(|sum, gain| TypedGain {
            amount: sum.amount.saturating_add(gain.amount),
            since: sum.since.min(gain.since),
        });
    Ok(total.value.map(|_| PostsSummary { total, gain }))
}
