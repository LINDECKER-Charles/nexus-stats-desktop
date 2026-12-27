use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{DayPoint, PostsDayPoint, TypedCounter};

/// Enough to name, illustrate and link a mod wherever it is mentioned.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ModRef {
    /// Nexus Mods global identifier. A string because it exceeds JavaScript's safe integers.
    pub uid: String,
    pub name: String,
    pub game_name: String,
    pub url: String,
    pub thumbnail_url: Option<String>,
    /// The UI blurs the thumbnail of adult mods.
    pub adult_content: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ModOverview {
    #[serde(flatten)]
    pub reference: ModRef,
    pub category: Option<String>,
    pub version: String,
    #[ts(type = "string")]
    pub created_at: Timestamp,
    #[ts(type = "string")]
    pub updated_at: Timestamp,
    #[ts(type = "number")]
    pub downloads: u64,
    pub endorsements: u32,
    #[ts(type = "number")]
    pub downloads_today: i64,
    pub endorsements_today: u32,
    #[ts(type = "number")]
    pub downloads_last_7_days: i64,
    pub endorsements_last_7_days: u32,
    #[ts(type = "string | null")]
    pub last_endorsed_at: Option<Timestamp>,
    /// Number of the "Posts" tab of its page, typed by the user. `null` until then.
    pub posts: Option<TypedCounter>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Endorsement {
    pub member_id: u32,
    pub member_name: String,
    pub member_avatar_url: Option<String>,
    pub member_profile_url: String,
    #[ts(type = "string")]
    pub endorsed_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ModDetail {
    pub overview: ModOverview,
    /// One point per day over the last 90 days, oldest first.
    pub history: Vec<DayPoint>,
    /// The same days.
    pub posts_history: Vec<PostsDayPoint>,
    /// Most recent first, at most 50.
    pub recent_endorsements: Vec<Endorsement>,
}
