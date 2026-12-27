//! Figures that no public access gives: the user types them. Posts under the mods, videos about
//! them, and the accounts that publish these videos.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::ModRef;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Platform {
    Youtube,
    Tiktok,
    Instagram,
}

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
pub struct TypedTotal {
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
    pub total: TypedTotal,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SocialAccount {
    #[ts(type = "number")]
    pub id: i64,
    pub platform: Platform,
    pub url: String,
    pub name: String,
    pub followers: Option<TypedCounter>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SocialAccountDraft {
    /// As pasted: the platform is read from it.
    pub url: String,
    /// Left empty, the one written in the link is used.
    pub name: String,
}

/// Each counter goes its own way: one may have been typed on a day the others were not.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoFigures {
    pub views: Option<TypedCounter>,
    pub likes: Option<TypedCounter>,
    pub comments: Option<TypedCounter>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Video {
    #[ts(type = "number")]
    pub id: i64,
    pub platform: Platform,
    pub url: String,
    pub title: String,
    pub thumbnail_url: Option<String>,
    #[ts(type = "string | null")]
    pub published_on: Option<Date>,
    /// One of the social accounts.
    #[ts(type = "number | null")]
    pub account_id: Option<i64>,
    /// Those that left the public list included.
    pub mods: Vec<ModRef>,
    pub figures: VideoFigures,
}

/// What the user read on the page of a video. `null` leaves a counter as it was.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoCounts {
    #[ts(type = "number | null")]
    pub views: Option<u64>,
    #[ts(type = "number | null")]
    pub likes: Option<u64>,
    #[ts(type = "number | null")]
    pub comments: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoReading {
    #[ts(type = "number")]
    pub video_id: i64,
    pub counts: VideoCounts,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoDraft {
    /// As pasted. It cannot lead to another video once saved.
    pub url: String,
    pub title: String,
    pub thumbnail_url: Option<String>,
    #[ts(type = "string | null")]
    pub published_on: Option<Date>,
    #[ts(type = "number | null")]
    pub account_id: Option<i64>,
    pub mod_uids: Vec<String>,
    /// Recorded for today, unless they are all `null`.
    pub counts: VideoCounts,
}

/// What a link leads to, before the video is saved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoPreview {
    pub platform: Platform,
    /// The same for every form of the link.
    pub url: String,
    /// `null` when the user has to type it: only `YouTube` titles can be looked up, when online.
    pub title: Option<String>,
    pub thumbnail_url: Option<String>,
    /// The same video, when it is already followed.
    pub known: Option<Video>,
}

/// Every video counts once, whatever the number of mods it is attached to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoTotals {
    pub videos: u32,
    pub views: TypedTotal,
    pub likes: TypedTotal,
    pub comments: TypedTotal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SocialOverview {
    /// In the order they were added.
    pub accounts: Vec<SocialAccount>,
    /// Most recently published first, then those whose day is unknown.
    pub videos: Vec<Video>,
    pub totals: VideoTotals,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoDay {
    #[ts(type = "string")]
    pub day: Date,
    /// What was typed that day.
    pub counts: VideoCounts,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct VideoHistory {
    pub video: Video,
    /// Only the days with a number, oldest first.
    pub days: Vec<VideoDay>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ModVideos {
    /// In the same order as in the overview.
    pub videos: Vec<VideoHistory>,
    pub totals: VideoTotals,
}
