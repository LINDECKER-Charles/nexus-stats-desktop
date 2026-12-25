use jiff::Timestamp;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Figure, ModRef};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ModEvent {
    #[ts(type = "string")]
    pub day: Date,
    pub mod_uid: String,
    pub mod_name: String,
    pub kind: ModEventKind,
    /// `null` when only the date of the update is known.
    pub version: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ModEventKind {
    Published,
    Updated,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ModAnalytics {
    #[serde(rename = "mod")]
    pub reference: ModRef,
    pub category: Option<String>,
    /// No longer public: its counters are the last ones seen.
    pub archived: bool,
    #[ts(type = "string")]
    pub created_at: Timestamp,
    /// Since the release.
    pub age_days: u32,
    /// `null` when no counter was read during the period.
    #[ts(type = "number | null")]
    pub downloads_gained: Option<i64>,
    /// Set when the gain also covers days before the period, back to that one.
    #[ts(type = "string | null")]
    pub downloads_since: Option<Date>,
    /// Set when the mod was discovered during the period: what it gained before is not known.
    #[ts(type = "string | null")]
    pub known_from: Option<Date>,
    /// `null` when the endorsements of the period are not known, or when the mod is left out.
    pub endorsements_gained: Option<u32>,
    #[ts(type = "number")]
    pub downloads_total: u64,
    pub endorsements_total: u32,
    /// Part of the downloads of the scope, from 0 to 1.
    pub total_share: Option<f64>,
    /// Endorsements per download since the release; `null` when there are too few downloads.
    pub endorsement_rate: Option<f64>,
    /// Since the release.
    pub downloads_per_day: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum BreakdownDimension {
    Mod,
    Game,
    Category,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum BreakdownMeasure {
    DownloadsGained,
    EndorsementsGained,
    DownloadsTotal,
}

/// How a figure splits. Corrections of a counter, which are negative, are left out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Breakdown {
    pub dimension: BreakdownDimension,
    pub measure: BreakdownMeasure,
    /// Largest first. Eight of them, or nine when a single one would be left behind the line. Empty
    /// when there is nothing to split.
    pub slices: Vec<BreakdownSlice>,
    /// Everything after the largest ones.
    pub others: Option<BreakdownOthers>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BreakdownSlice {
    /// `null` for the mods without a category.
    pub label: Option<String>,
    #[ts(type = "number")]
    pub value: i64,
    /// From 0 to 1.
    pub share: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BreakdownOthers {
    pub count: u32,
    #[ts(type = "number")]
    pub value: i64,
    pub share: f64,
}

/// When the endorsements of the period were given, in local time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EndorsementTiming {
    /// From Monday to Sunday; `null` when the endorsements of the period are not known.
    pub weekdays: Option<Vec<u32>>,
    /// From midnight to 23:00.
    pub hours: Option<Vec<u32>>,
    /// Enough endorsements to look for a habit.
    pub significant: bool,
}

/// Members behind the endorsements of the period.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct EndorserStats {
    /// `null` when the endorsements of the period are not known.
    pub members: Option<u32>,
    /// Members who endorsed several mods of the scope.
    pub loyal_members: Option<u32>,
    /// Loyal members who endorsed the most mods, at most 10.
    pub top: Vec<LoyalMember>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct LoyalMember {
    pub member_id: u32,
    pub member_name: String,
    pub member_avatar_url: Option<String>,
    pub member_profile_url: String,
    pub mods: u32,
    #[ts(type = "string")]
    pub last_endorsed_at: Timestamp,
}

/// Gains per day of a mod before and after one of its updates. A comparison, not a cause.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct UpdateEffect {
    #[ts(type = "string")]
    pub day: Date,
    #[serde(rename = "mod")]
    pub reference: ModRef,
    pub version: Option<String>,
    /// Days compared on each side; the day of the update opens the second one.
    pub days: u32,
    /// `previous` is the average per day before the update, `value` the one after it.
    pub downloads: Figure,
    pub endorsements: Figure,
    /// The same mod had another update during the days compared.
    pub overlapping: bool,
}

/// Account-wide downloads of one calendar month.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AnalyticsMonth {
    pub year: i32,
    pub month: u32,
    #[ts(type = "number")]
    pub downloads: u64,
    #[ts(type = "number")]
    pub unique_downloads: u64,
    /// Unique downloads per download; `null` when there are too few of them.
    pub unique_share: Option<f64>,
    /// The current month: its figures will still move.
    pub in_progress: bool,
}
