use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Account, ActivityItem, ModRef};

/// Gains of one local calendar day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DayPoint {
    #[ts(type = "string")]
    pub day: Date,
    /// `null` when the app observed no download counter that day: unknown is not zero.
    #[ts(type = "number | null")]
    pub downloads: Option<i64>,
    /// `null` before the first day covered by the endorsement history.
    pub endorsements: Option<u32>,
}

/// Account-wide downloads of one calendar month, as published by Nexus Mods.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct MonthPoint {
    pub year: i32,
    pub month: u32,
    #[ts(type = "number")]
    pub downloads: u64,
    #[ts(type = "number")]
    pub unique_downloads: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DayTotals {
    #[ts(type = "number")]
    pub downloads: i64,
    pub endorsements: u32,
    /// Mods that gained at least one download or endorsement.
    pub active_mods: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ModDayStats {
    #[serde(rename = "mod")]
    pub reference: ModRef,
    #[ts(type = "number")]
    pub downloads_gained: i64,
    pub endorsements_gained: u32,
    /// Counters at the end of that day.
    #[ts(type = "number")]
    pub downloads_total: u64,
    pub endorsements_total: u32,
}

/// What each mod did on a given local day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DailySummary {
    #[ts(type = "string")]
    pub day: Date,
    /// `false` when no download counter was read that day: gains of downloads are then unknown, not
    /// zero. Endorsements are dated, so they are known all the same.
    pub observed: bool,
    /// Set when the app did not run the day before: downloads then cover everything gained since
    /// that older day.
    #[ts(type = "string | null")]
    pub downloads_since: Option<Date>,
    pub totals: DayTotals,
    /// `null` when the previous day was not observed.
    pub previous_totals: Option<DayTotals>,
    /// Every tracked mod, most active first.
    pub mods: Vec<ModDayStats>,
    /// Bounds of the days that can be browsed.
    #[ts(type = "string")]
    pub first_day: Date,
    #[ts(type = "string")]
    pub last_day: Date,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AccountTotals {
    pub mods: u32,
    #[ts(type = "number")]
    pub downloads: u64,
    #[ts(type = "number")]
    pub unique_downloads: u64,
    #[ts(type = "number")]
    pub endorsements: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Dashboard {
    pub account: Account,
    pub totals: AccountTotals,
    pub today: DailySummary,
    /// Last 30 days, oldest first.
    pub history: Vec<DayPoint>,
    /// Last 12 months at most, oldest first.
    pub monthly: Vec<MonthPoint>,
    /// Most recent first, at most 10.
    pub recent_activity: Vec<ActivityItem>,
    pub unread_activity: u32,
}
