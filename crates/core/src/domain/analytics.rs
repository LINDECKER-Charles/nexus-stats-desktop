use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{
    AnalyticsMonth, Breakdown, EndorsementTiming, EndorserStats, ModAnalytics, ModEvent,
    UpdateEffect, VideoGains,
};

/// What the analytics screen is about. Every figure follows it, but for the months.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AnalyticsQuery {
    pub period: AnalyticsPeriod,
    pub scope: AnalyticsScope,
}

/// Periods end today, custom ones aside.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum AnalyticsPeriod {
    Days {
        count: u32,
    },
    /// The last twelve months.
    Year,
    /// Since the first figure known.
    All,
    /// Both ends included.
    Custom {
        #[ts(type = "string")]
        first: Date,
        #[ts(type = "string")]
        last: Date,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum AnalyticsScope {
    All,
    Game { name: String },
    Mods { uids: Vec<String> },
}

/// Local days, both ends included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DayRange {
    #[ts(type = "string")]
    pub first: Date,
    #[ts(type = "string")]
    pub last: Date,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Analytics {
    pub range: DayRange,
    /// Days of the range that are over, the only ones that comparisons rest on; `null` when there
    /// is nothing to compare, which every figure explains.
    pub compared_range: Option<DayRange>,
    /// As many days, just before the range.
    pub previous_range: Option<DayRange>,
    pub coverage: AnalyticsCoverage,
    pub summary: AnalyticsSummary,
    /// From the finest to the coarsest granularity that suits the length of the period.
    pub series: Vec<AnalyticsSeries>,
    /// Releases and updates of the period, oldest first.
    pub events: Vec<ModEvent>,
    /// Mods of the scope, whatever they gained.
    pub mods: Vec<ModAnalytics>,
    pub breakdowns: Vec<Breakdown>,
    pub timing: EndorsementTiming,
    pub endorsers: EndorserStats,
    /// Most recent first, cut to a bounded number.
    pub updates: Vec<UpdateEffect>,
    /// Updates of the period, those left out included.
    pub updates_total: u32,
    pub account: AccountAnalytics,
    /// One entry per connected platform, in the order of the channels.
    pub videos: Vec<VideoGains>,
}

/// How much of the period is known.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AnalyticsCoverage {
    /// Set when downloads are only known from a later day than the first one.
    #[ts(type = "string | null")]
    pub downloads_from: Option<Date>,
    /// Set when readings of the period also hold downloads gained since that older day.
    #[ts(type = "string | null")]
    pub downloads_since: Option<Date>,
    /// Days without any reading, from the first one or the first release on. Their downloads are in
    /// the next reading.
    pub unobserved_days: u32,
    /// Set when the last synchronisation came before the end of the period: what followed is not
    /// known yet.
    #[ts(type = "string | null")]
    pub read_until: Option<Date>,
    /// Set when no mod of the scope is public any more: the figures stop the day before.
    #[ts(type = "string | null")]
    pub withdrawn_on: Option<Date>,
    /// Set when older endorsements exist that are not known, and the period may hold some.
    #[ts(type = "string | null")]
    pub endorsements_from: Option<Date>,
    /// Older endorsements are still being read, a few at each synchronisation.
    pub endorsements_loading: bool,
    /// Mods left out of every count of endorsements: theirs are not up to date, or were not all read
    /// before the mod was removed.
    pub unread_mods: u32,
}

/// Why a figure, or its comparison, is unknown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum UnknownReason {
    /// No counter was read.
    NotObserved,
    /// Counters were read for the first time: there is nothing to count gains from yet.
    FirstReading,
    /// The endorsements of that time are not known.
    NotCovered,
    /// It takes at least one complete day.
    NoCompleteDay,
    /// Fewer than three complete days went by since the update.
    TooRecent,
    /// The update came less than three complete days after the release.
    TooCloseToRelease,
    /// The mod was not published yet.
    NotPublished,
    /// The mod was removed from the public list.
    Withdrawn,
    /// Nothing was gained on any single day.
    NoGain,
    /// The figures it would rest on are too small to mean anything.
    TooFew,
    /// There is nothing before the whole history.
    NoPreviousPeriod,
    /// One side is not fully known, or shares a reading with the other one.
    Incomplete,
}

/// A figure next to the one it is compared with. Today counts in the value but not in the
/// comparison, since a day in progress says nothing next to a whole one.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Figure {
    pub value: Option<f64>,
    /// Set when `value` is `null`.
    pub unknown: Option<UnknownReason>,
    /// The figure over the days that are over, which `previous` is compared with.
    pub compared: Option<f64>,
    pub previous: Option<f64>,
    /// From `previous` to `compared`.
    pub change: Option<f64>,
    /// Relative change; `null` on a base too small to speak of a trend.
    pub change_ratio: Option<f64>,
    /// Set when `change` is `null` although `value` is known.
    pub incomparable: Option<UnknownReason>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AnalyticsSummary {
    pub downloads: Figure,
    pub endorsements: Figure,
    /// Endorsements per download, over the days for which both are known.
    pub endorsement_rate: Figure,
    /// These days, `null` when the rate is unknown.
    pub endorsement_rate_range: Option<DayRange>,
    /// Over complete days only: neither today nor the first day of tracking. A reading that covers
    /// several days counts for as much on each of them.
    pub downloads_per_day: Figure,
    /// Days of the period the average rests on.
    pub measured_days: u32,
    /// Set when the average rests on a reading that also covers days before the period, back to
    /// that one.
    #[ts(type = "string | null")]
    pub measured_since: Option<Date>,
    pub best_day: Figure,
    #[ts(type = "string | null")]
    pub best_day_on: Option<Date>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Granularity {
    Day,
    /// From Monday to Sunday.
    Week,
    Month,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AnalyticsSeries {
    pub granularity: Granularity,
    /// Oldest first. The ends are cut to the period.
    pub points: Vec<SeriesPoint>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SeriesPoint {
    pub range: DayRange,
    /// Holds today: the figures will still move.
    pub in_progress: bool,
    pub downloads: PointGain,
    pub endorsements: PointGain,
    /// The three below are those of the whole account, whatever the scope.
    pub unique_downloads: PointGain,
    pub kudos: PointGain,
    pub profile_views: PointGain,
}

/// What a counter gained during one step of a series.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct PointGain {
    /// `null` when nothing was read during the step.
    #[ts(type = "number | null")]
    pub gained: Option<i64>,
    /// Set when `gained` is `null`.
    pub unknown: Option<UnknownReason>,
    /// Gained since the beginning of the period.
    #[ts(type = "number | null")]
    pub cumulative: Option<i64>,
    /// Set when a reading covers days on both sides of the step: what the step gained if all of
    /// these days were alike. Drawing `gained` instead would show a peak that never happened.
    pub estimated: Option<f64>,
    /// Set when the gain also covers earlier steps, back to that day.
    #[ts(type = "string | null")]
    pub since: Option<Date>,
    /// Part of the step is not known.
    pub incomplete: bool,
}

/// Counters that Nexus Mods only publishes for the whole account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AccountAnalytics {
    pub unique_downloads: AccountCounter,
    pub kudos: AccountCounter,
    pub profile_views: AccountCounter,
    /// Every known month, oldest first.
    pub monthly: Vec<AnalyticsMonth>,
    /// Older months are still being read.
    pub monthly_loading: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AccountCounter {
    /// Now.
    #[ts(type = "number")]
    pub total: u64,
    /// Over the period.
    pub gained: Figure,
    /// Set when the counter is only known from a later day than the first one.
    #[ts(type = "string | null")]
    pub from: Option<Date>,
}
