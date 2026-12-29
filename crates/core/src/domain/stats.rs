use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Account, ActivityItem, ModRef, PlatformDay, PostsSummary, VideoCounts, VideoRef};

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

/// What the counters that only exist for the whole account gained on one local day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AccountGains {
    #[ts(type = "number")]
    pub kudos: i64,
    #[ts(type = "number")]
    pub profile_views: i64,
    /// Set when the app did not run the day before: the gains then go back to that older day.
    #[ts(type = "string | null")]
    pub since: Option<Date>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AccountDayPoint {
    #[ts(type = "string")]
    pub day: Date,
    /// `null` when nothing was read that day, or nothing before it to compare with.
    pub gains: Option<AccountGains>,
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

/// A change in the public counters can be negative, for instance after a comment is deleted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoChanges {
    pub views: Option<i64>,
    pub likes: Option<i64>,
    pub comments: Option<i64>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VideoPartial {
    pub views: bool,
    pub likes: bool,
    pub comments: bool,
}

/// Inclusive calendar window ending on the selected day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct VideoPeriod {
    pub days: u8,
    // Signed gains. Missing counters stay null even when another counter is available.
    #[ts(as = "VideoCounts")]
    pub gained: VideoChanges,
    // A reported value covers only part of the window since publication.
    pub partial: VideoPartial,
    // At least one gain uses observed counters instead of a platform report.
    pub observed: bool,
}

/// A followed video appears once here, even when it belongs to several mods.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DailyVideo {
    pub video: VideoRef,
    #[ts(type = "string")]
    pub published_on: Date,
    pub mods: Vec<ModRef>,
    #[ts(type = "string | null")]
    pub read_on: Option<Date>,
    pub totals: VideoCounts,
    // Only the figures supplied by the platform for this day.
    pub gained: VideoCounts,
    pub periods: Vec<VideoPeriod>,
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
    /// `null` when nothing was read that day, or nothing before it to compare with.
    pub account_gains: Option<AccountGains>,
    /// The same for the previous day.
    pub previous_account_gains: Option<AccountGains>,
    /// `null` until a first number of posts is typed.
    pub posts: Option<PostsSummary>,
    /// One entry per connected platform, in the order of the channels.
    pub platforms: Vec<PlatformDay>,
    pub videos: Vec<DailyVideo>,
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
    /// The same days, for the counters of the whole account.
    pub account_history: Vec<AccountDayPoint>,
    /// Last 12 months at most, oldest first.
    pub monthly: Vec<MonthPoint>,
    /// Most recent first, at most 10.
    pub recent_activity: Vec<ActivityItem>,
    pub unread_activity: u32,
}
