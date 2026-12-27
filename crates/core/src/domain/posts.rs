//! Posts under the mods. No public access gives their number: the user types it.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Difference between two numbers typed on different days. Negative when the counter went down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TypedGain {
    #[ts(type = "number")]
    pub amount: i64,
    /// Day of the number it is counted from, however old.
    #[ts(type = "string")]
    pub since: Date,
}

/// Latest number typed for a counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TypedCounter {
    #[ts(type = "number")]
    pub value: u64,
    /// Day it was typed.
    #[ts(type = "string")]
    pub day: Date,
    /// `null` for the first number: there is nothing to compare it with.
    pub gain: Option<TypedGain>,
}

/// Sum of the latest number of several items. Those without any are counted apart, never as zero.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct CounterTotal {
    /// `null` when no item has a number.
    #[ts(type = "number | null")]
    pub value: Option<u64>,
    /// Items left out, for lack of a number.
    pub unknown: u32,
}

/// Posts under the public mods of the account, as known at the end of a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PostsSummary {
    pub total: CounterTotal,
    /// Gains of the numbers typed that day, counted from the oldest day they are compared with.
    /// `null` when none was typed, or none had a previous one.
    pub gain: Option<TypedGain>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PostsDayPoint {
    #[ts(type = "string")]
    pub day: Date,
    /// `null` when no number was typed that day, or none before it.
    pub gain: Option<TypedGain>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ModPostsReading {
    pub mod_uid: String,
    #[ts(type = "number")]
    pub posts: u64,
}
