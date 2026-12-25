//! Gains of a mod before and after its updates.

use std::collections::HashMap;

use jiff::ToSpan;
use jiff::civil::Date;
use rusqlite::{Connection, named_params};

use super::coverage::first_whole_day;
use super::events::{Events, Update};
use super::figures::{Known, number, ratio};
use super::horizon::Horizon;
use super::range::Compared;
use super::range::days_between;
use super::readings::{Reading, Readings};
use super::scope::{Scope, ScopedMod};
use crate::clock::Clock;
use crate::domain::{DayRange, Figure, UnknownReason, UpdateEffect};
use crate::error::CoreResult;
use crate::storage::convert::{day as day_column, optional_day, to_json};

const MAX_UPDATES: usize = 20;
/// Whole weeks when possible, as downloads follow the days of the week.
pub const MAX_DAYS: i64 = 7;
const MIN_DAYS: i64 = 3;

/// Days compared for one update, which opens the second range.
struct Comparison<'a> {
    update: &'a Update,
    subject: &'a ScopedMod,
    /// What is missing when there are too few days.
    ranges: Result<Compared, UnknownReason>,
}

impl Comparison<'_> {
    fn whole(&self) -> Option<DayRange> {
        self.ranges.ok().map(|ranges| DayRange {
            first: ranges.previous.first,
            last: ranges.current.last,
        })
    }
}

/// The most recent updates of the range, most recent first, and how many the range holds.
pub fn effects(
    conn: &Connection,
    clock: &dyn Clock,
    scope: &Scope,
    events: &Events,
    range: DayRange,
    horizon: Horizon,
) -> CoreResult<(Vec<UpdateEffect>, u32)> {
    let within = || {
        events
            .updates()
            .iter()
            .filter(|item| range.contains(item.day))
    };
    let comparisons: Vec<Comparison<'_>> = within()
        .rev()
        .take(MAX_UPDATES)
        .map(|update| compare(update, &scope.mods[update.mod_index], horizon.today))
        .collect();
    let downloads = downloads_around(conn, &comparisons, horizon)?;
    let endorsements = endorsements_around(conn, clock, &comparisons)?;
    let nothing = Readings::new(Vec::new(), horizon);
    let effects = comparisons
        .iter()
        .enumerate()
        .map(|(index, comparison)| UpdateEffect {
            day: comparison.update.day,
            reference: comparison.subject.reference.clone(),
            version: comparison.update.version.clone(),
            days: comparison.ranges.map_or(0, |days| days.current.length()),
            downloads: downloads_figure(comparison, downloads.get(&index).unwrap_or(&nothing)),
            endorsements: endorsements_figure(clock, comparison, &endorsements, index, horizon),
            overlapping: is_overlapping(comparison, events),
        })
        .collect();
    Ok((effects, u32::try_from(within().count()).unwrap_or(u32::MAX)))
}

/// The same mod had another update during the days compared.
fn is_overlapping(comparison: &Comparison<'_>, events: &Events) -> bool {
    comparison.whole().is_some_and(|whole| {
        let updates = events.updates().iter();
        let same_mod = updates.filter(|other| other.mod_index == comparison.update.mod_index);
        same_mod.filter(|other| whole.contains(other.day)).count() > 1
    })
}

fn compare<'a>(update: &'a Update, subject: &'a ScopedMod, today: Date) -> Comparison<'a> {
    let since_release = days_between(subject.created_on, update.day) - 1;
    let since_update = days_between(update.day, subject.archived_on.unwrap_or(today));
    let length = since_release.min(since_update).min(MAX_DAYS);
    let current = DayRange {
        first: update.day,
        last: update.day.saturating_add((length - 1).days()),
    };
    // What will never change comes first: waiting only helps with the last one.
    let ranges = if since_release < MIN_DAYS {
        Err(UnknownReason::TooCloseToRelease)
    } else if since_update >= MIN_DAYS {
        Ok(Compared {
            current,
            previous: current.preceding(),
        })
    } else if subject.archived_on.is_some() {
        Err(UnknownReason::Withdrawn)
    } else {
        Err(UnknownReason::TooRecent)
    };
    Comparison {
        update,
        subject,
        ranges,
    }
}

fn downloads_figure(comparison: &Comparison<'_>, readings: &Readings) -> Figure {
    let gained = |range: DayRange| -> Option<i64> {
        readings
            .total(range)
            .filter(|_| readings.is_complete(range))
    };
    match comparison.ranges {
        Ok(days) => figure(days.previous, gained(days.previous), gained(days.current)),
        Err(reason) => Figure::unknown(reason),
    }
}

fn endorsements_figure(
    clock: &dyn Clock,
    comparison: &Comparison<'_>,
    counts: &HashMap<(usize, bool), i64>,
    index: usize,
    horizon: Horizon,
) -> Figure {
    let days = match comparison.ranges {
        Ok(days) => days,
        Err(reason) => return Figure::unknown(reason),
    };
    let subject = comparison.subject;
    let from = subject.endorsements_from;
    let known = subject.endorsements_read
        && from.is_none_or(|from| first_whole_day(clock, from) <= days.previous.first)
        && horizon
            .read_until
            .is_some_and(|day| days.current.last < day);
    if !known {
        return Figure::unknown(UnknownReason::NotCovered);
    }
    let count = |after: bool| counts.get(&(index, after)).copied().or(Some(0));
    figure(days.previous, count(false), count(true))
}

/// Averages per day, on both sides of the update.
fn figure(range: DayRange, before: Option<i64>, after: Option<i64>) -> Figure {
    let days = i64::from(range.length());
    let per_day = |gained: Option<i64>| -> Known {
        gained
            .map(|gained| ratio(gained, days))
            .ok_or(UnknownReason::Incomplete)
    };
    let value = per_day(after);
    let sides = value.and_then(|after| Ok((after, per_day(before)?)));
    Figure::compared(value, sides, number(before.unwrap_or_default()))
}

/// Bounds of every comparison, for a single query whatever their number.
fn bounds<T>(
    comparisons: &[Comparison<'_>],
    bound: impl Fn(DayRange) -> (T, T),
) -> Vec<(usize, String, T, T)> {
    comparisons
        .iter()
        .enumerate()
        .filter_map(|(index, comparison)| {
            let (first, last) = bound(comparison.whole()?);
            Some((index, comparison.subject.uid().to_owned(), first, last))
        })
        .collect()
}

fn downloads_around(
    conn: &Connection,
    comparisons: &[Comparison<'_>],
    horizon: Horizon,
) -> CoreResult<HashMap<usize, Readings>> {
    let asked = bounds(comparisons, |range| {
        (range.first.to_string(), range.last.to_string())
    });
    let mut statement = conn.prepare_cached(
        "SELECT q.value ->> 0 AS position, s.day AS day, s.baseline_day AS baseline,
                s.downloads_close - s.downloads_open AS gained
         FROM json_each(?1) q CROSS JOIN daily_stats s ON s.mod_uid = q.value ->> 1
             AND s.day BETWEEN q.value ->> 2 AND q.value ->> 3
         ORDER BY position, day",
    )?;
    let mut rows = statement.query([to_json(&asked)?])?;
    let mut readings: HashMap<usize, Vec<Reading>> = HashMap::new();
    while let Some(row) = rows.next()? {
        let position: i64 = row.get("position")?;
        readings
            .entry(usize::try_from(position).unwrap_or(0))
            .or_default()
            .push(Reading {
                day: day_column(row, "day")?,
                gained: row.get("gained")?,
                baseline: optional_day(row, "baseline")?,
                is_release: false,
            });
    }
    Ok(readings
        .into_iter()
        .map(|(position, rows)| (position, Readings::new(rows, horizon)))
        .collect())
}

/// Endorsements of each comparison, before (`false`) and after (`true`) the update.
fn endorsements_around(
    conn: &Connection,
    clock: &dyn Clock,
    comparisons: &[Comparison<'_>],
) -> CoreResult<HashMap<(usize, bool), i64>> {
    let asked = bounds(comparisons, |range| {
        let end = clock.bounds_of(range.last).end;
        (clock.start_of(range.first).as_second(), end.as_second())
    });
    let mut statement = conn.prepare_cached(
        "SELECT q.value ->> 0 AS position, e.endorsed_at AS endorsed_at
         FROM json_each(:asked) q CROSS JOIN endorsements e ON e.mod_uid = q.value ->> 1
             AND e.endorsed_at >= q.value ->> 2 AND e.endorsed_at < q.value ->> 3",
    )?;
    let updated_at: Vec<i64> = comparisons
        .iter()
        .map(|comparison| clock.start_of(comparison.update.day).as_second())
        .collect();
    let mut rows = statement.query(named_params! { ":asked": to_json(&asked)? })?;
    let mut counts = HashMap::new();
    while let Some(row) = rows.next()? {
        let position = usize::try_from(row.get::<_, i64>("position")?).unwrap_or(0);
        let endorsed_at: i64 = row.get("endorsed_at")?;
        let after = endorsed_at >= updated_at[position];
        *counts.entry((position, after)).or_insert(0) += 1;
    }
    Ok(counts)
}
