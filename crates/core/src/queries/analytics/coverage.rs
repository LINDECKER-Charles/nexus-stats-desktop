//! What can be said of the endorsements of a period.

use jiff::Timestamp;
use jiff::civil::Date;
use rusqlite::Connection;

use super::horizon::Horizon;
use super::scope::{Scope, ScopedMod};
use crate::clock::Clock;
use crate::domain::DayRange;
use crate::error::CoreResult;
use crate::storage::convert::to_json;

#[derive(Debug, Clone)]
pub struct Coverage {
    /// Part of the period whose endorsements are all known; `None` when no day is.
    pub known: Option<DayRange>,
    /// Set when older endorsements exist that are not known, and the period may hold some.
    pub limited_to: Option<Date>,
    /// Older endorsements are still to be read.
    pub loading: bool,
    /// Mods of the period that are not included.
    pub unread_mods: u32,
    /// Day of the last synchronisation, unless it is today: its end is not known.
    cut_on: Option<Date>,
    /// By position in the scope.
    included: Vec<bool>,
}

impl Coverage {
    pub fn of(scope: &Scope, clock: &dyn Clock, horizon: Horizon, range: DayRange) -> Self {
        let concerned = |item: &&ScopedMod| item.counts_on(range.first);
        let limit = known_from(clock, scope.mods.iter().filter(concerned));
        let first = limit.map_or(range.first, |day| day.max(range.first));
        let included: Vec<bool> = scope
            .mods
            .iter()
            .map(|item| item.endorsements_read && whole_from(clock, item) <= Some(first))
            .collect();
        let is_included = |(_, included): &(&ScopedMod, &bool)| **included;
        let (read, unread): (Vec<_>, Vec<_>) = scope
            .mods
            .iter()
            .zip(&included)
            .filter(|(item, _)| concerned(item))
            .partition(is_included);
        Self {
            known: horizon
                .reached(range)
                .map(|reached| DayRange { first, ..reached })
                .filter(|known| !read.is_empty() && known.first <= known.last),
            limited_to: limit.filter(|day| *day >= range.first),
            loading: read.iter().any(|(item, _)| item.can_be_completed()),
            unread_mods: u32::try_from(unread.len()).unwrap_or(u32::MAX),
            cut_on: horizon.read_until.filter(|day| *day < horizon.today),
            included,
        }
    }

    pub fn includes(&self, mod_index: usize) -> bool {
        self.included[mod_index]
    }

    /// Every endorsement of the range is known, for every mod.
    pub fn is_complete(&self, range: DayRange) -> bool {
        self.unread_mods == 0 && self.is_whole(range)
    }

    /// The same, for the mods that are included.
    pub fn is_whole(&self, range: DayRange) -> bool {
        self.known.and_then(|known| known.overlap(range)) == Some(range)
            && !self.cut_on.is_some_and(|day| range.contains(day))
    }
}

/// First day known in full; `None` when every one is.
fn whole_from(clock: &dyn Clock, item: &ScopedMod) -> Option<Date> {
    let from = item.endorsements_from?;
    Some(first_whole_day(clock, from))
}

/// First local day known from its first instant.
pub fn first_whole_day(clock: &dyn Clock, from: Timestamp) -> Date {
    let day = clock.day_of(from);
    if clock.start_of(day) >= from {
        day
    } else {
        day.tomorrow().unwrap_or(day)
    }
}

/// A scope is known as far back as its least known mod. One that was removed will never be
/// completed: it only sets the limit when no public mod does.
fn known_from<'a>(
    clock: &dyn Clock,
    mods: impl Iterator<Item = &'a ScopedMod> + Clone,
) -> Option<Date> {
    let read = mods.filter(|item| item.endorsements_read);
    let any_public = read.clone().any(|item| item.archived_on.is_none());
    read.filter(|item| !any_public || item.archived_on.is_none())
        .filter_map(|item| whole_from(clock, item))
        .max()
}

/// First day whose endorsements are known and worth showing: the first endorsement of all when
/// every one is known.
pub fn first_day(conn: &Connection, clock: &dyn Clock, scope: &Scope) -> CoreResult<Option<Date>> {
    if let Some(day) = known_from(clock, scope.mods.iter()) {
        return Ok(Some(day.min(clock.today())));
    }
    let complete: Vec<&str> = scope
        .mods
        .iter()
        .filter(|item| item.endorsements_read && item.endorsements_from.is_none())
        .map(ScopedMod::uid)
        .collect();
    let first: Option<i64> = conn
        .prepare_cached(
            "SELECT MIN((SELECT MIN(endorsed_at) FROM endorsements WHERE mod_uid = u.value))
             FROM json_each(?1) u",
        )?
        .query_row([to_json(&complete)?], |row| row.get(0))?;
    Ok(first
        .and_then(|seconds| Timestamp::from_second(seconds).ok())
        .map(|instant| clock.day_of(instant)))
}
