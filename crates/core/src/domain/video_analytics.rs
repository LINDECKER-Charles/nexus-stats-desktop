//! What the videos about the mods of the analytics scope gained, as each platform gave it.
//!
//! Only the gains the platform gives are shown: nothing is compared, accumulated or added up
//! across platforms. A week or a month adds up the days the platform gave, as its own reports do.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{DayRange, Granularity, Platform, VideoCounts};

/// One connected platform.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoGains {
    pub platform: Platform,
    /// Followed videos about the mods of the scope; every followed one when the scope is all.
    pub videos: u32,
    /// Last day the platform gave a gain for. `null` before the first one.
    #[ts(type = "string | null")]
    pub given_until: Option<Date>,
    /// The granularities of `Analytics.series`. Empty when it gave nothing for the period.
    pub series: Vec<VideoGainSeries>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoGainSeries {
    pub granularity: Granularity,
    /// Oldest first, from the first step the platform gave something for.
    pub points: Vec<VideoGainPoint>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoGainPoint {
    pub range: DayRange,
    /// Gains the platform gave for the days of the step, added up. `null` when it gave none.
    pub gained: VideoCounts,
    /// The platform has not given every day of the step yet.
    pub incomplete: bool,
}
