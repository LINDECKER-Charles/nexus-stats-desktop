use jiff::Timestamp;
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{AlertTrigger, ModRef};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum ActivityKind {
    Endorsement {
        member_name: String,
        member_avatar_url: Option<String>,
        member_profile_url: String,
    },
    ModPublished,
    ModUpdated {
        version: String,
    },
    AlertTriggered {
        trigger: AlertTrigger,
        /// Value that fired the rule: the gain of the day or the total reached.
        #[ts(type = "number")]
        value: u64,
        /// Set when the gain spans several days because the app was not running.
        #[ts(type = "string | null")]
        since: Option<Date>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ActivityItem {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "string")]
    pub occurred_at: Timestamp,
    pub read: bool,
    #[serde(rename = "mod")]
    pub reference: ModRef,
    pub kind: ActivityKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ActivityFilter {
    All,
    Endorsements,
    Mods,
    Alerts,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ActivityPage {
    /// Most recent first.
    pub items: Vec<ActivityItem>,
    /// Pass it back to get the next page; `null` on the last one.
    pub next_cursor: Option<String>,
    pub unread: u32,
}
