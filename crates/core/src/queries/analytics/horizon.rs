//! Days about which something can be known at all.

use jiff::civil::Date;

use super::range::Compared;
use super::scope::Scope;
use crate::days;
use crate::domain::{DayRange, UnknownReason};

/// Days during which at least one mod of a scope was public. A counter of the account has no end.
#[derive(Debug, Clone, Copy, Default)]
pub struct Life {
    published: Option<Date>,
    /// Day the last mod left the public list.
    pub withdrawn: Option<Date>,
}

impl Life {
    pub fn of(scope: &Scope) -> Self {
        let all_removed = scope.mods.iter().all(|item| item.archived_on.is_some());
        let last_removal = scope.mods.iter().filter_map(|item| item.archived_on).max();
        Self {
            published: scope.mods.iter().map(|item| item.created_on).min(),
            withdrawn: last_removal.filter(|_| all_removed),
        }
    }

    pub fn within(self, range: DayRange) -> Option<DayRange> {
        range.overlap(DayRange {
            first: self.published.unwrap_or(range.first),
            last: self.withdrawn.map_or(range.last, days::previous),
        })
    }

    /// Why nothing could happen during a range, if so.
    pub fn absence(self, range: DayRange) -> Option<UnknownReason> {
        if self.within(range).is_some() {
            None
        } else if self.published.is_some_and(|day| day > range.last) {
            Some(UnknownReason::NotPublished)
        } else {
            Some(UnknownReason::Withdrawn)
        }
    }

    /// Two periods are only compared when mods were public until the end of the last one, and
    /// already during the first one.
    pub fn compare(self, compared: Compared) -> Result<Compared, UnknownReason> {
        if self
            .withdrawn
            .is_some_and(|day| day <= compared.current.last)
        {
            return Err(UnknownReason::Withdrawn);
        }
        self.absence(compared.previous).map_or(Ok(compared), Err)
    }
}

/// How far the figures can go.
#[derive(Debug, Clone, Copy)]
pub struct Horizon {
    pub today: Date,
    /// Day of the last synchronisation: nothing is known of what followed.
    pub read_until: Option<Date>,
    pub life: Life,
}

impl Horizon {
    /// The same one for a counter of the account, which does not depend on the mods.
    pub fn of_account(self) -> Self {
        Self {
            life: Life::default(),
            ..self
        }
    }

    /// Part of a range that the last synchronisation reached.
    pub fn reached(self, range: DayRange) -> Option<DayRange> {
        let alive = self.life.within(range)?;
        let last = alive.last.min(self.read_until?);
        (range.first <= last).then_some(DayRange { last, ..range })
    }
}
