//! What the followed videos of each platform did on a local day.
//!
//! Counters are added up within one platform only and shown as the platform gave them: `YouTube`
//! forbids figures computed from its own, so no difference is ever made here.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{CounterReading, CounterTotal, Platform};

/// One counter of the followed videos of a platform.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CounterOfDay {
    /// Sum of the latest value of each video, as known at the end of the day.
    pub total: CounterTotal,
    /// The same at the end of the day before. `null` when none of the videos had this number yet.
    pub previous: Option<CounterTotal>,
    /// What the platform says the videos gained that day. `null` while it says nothing: `YouTube`
    /// gives a day two or three days later.
    #[ts(type = "number | null")]
    pub gained: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PlatformDay {
    pub platform: Platform,
    /// Videos followed now. Those that were not read before that day count as unknown.
    pub videos: u32,
    /// Latest day the videos were read, up to that day. `null` when they were not read by then.
    #[ts(type = "string | null")]
    pub read_on: Option<Date>,
    /// Latest day they were read before that day: the one `previous` comes from.
    #[ts(type = "string | null")]
    pub previous_on: Option<Date>,
    pub views: CounterOfDay,
    pub likes: CounterOfDay,
    pub comments: CounterOfDay,
    /// Followers of the channel as known at the end of the day, next to an earlier reading.
    pub followers: Option<CounterReading>,
}
