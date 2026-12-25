use std::collections::HashMap;

use jiff::civil::Date;

use crate::alerts::{CounterChange, Observation};
use crate::nexus::RemoteMod;
use crate::storage::mods::StoredMod;

/// Counters of a mod before the synchronisation. All zero for one that did not exist yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct Counters {
    pub downloads: u64,
    pub endorsements: u32,
}

impl Counters {
    pub const fn of(stored: &StoredMod) -> Self {
        Self {
            downloads: stored.downloads,
            endorsements: stored.endorsements,
        }
    }
}

/// A mod as published now, next to what it was.
pub struct Change<'a> {
    pub remote: &'a RemoteMod,
    pub before: Counters,
    /// Downloads.
    pub gained_today: i64,
    /// Day the downloads are counted from, when known.
    pub baseline_day: Option<Date>,
}

impl Change<'_> {
    pub fn observation(&self, endorsed_today: &HashMap<String, u32>) -> Observation {
        let uid = &self.remote.uid;
        Observation {
            mod_uid: uid.clone(),
            downloads: CounterChange {
                before: self.before.downloads,
                after: self.remote.downloads,
                gained_today: self.gained_today,
                baseline_day: self.baseline_day,
            },
            endorsements: CounterChange {
                before: self.before.endorsements.into(),
                after: self.remote.endorsements.into(),
                gained_today: endorsed_today.get(uid).copied().unwrap_or(0).into(),
                // Endorsements are dated, so their gain never spills over from other days.
                baseline_day: None,
            },
        }
    }
}
