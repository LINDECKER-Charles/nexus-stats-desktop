use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{ModRef, VideoCounter};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Metric {
    Downloads,
    Endorsements,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum AlertTrigger {
    /// Someone endorsed the mod.
    NewEndorsement,
    /// The mod gained at least `threshold` within one local day. Fires once per mod and day.
    DailyGain {
        metric: Metric,
        #[ts(type = "number")]
        threshold: u64,
    },
    /// The total crossed `value`. Fires once per mod.
    TotalReached {
        metric: Metric,
        #[ts(type = "number")]
        value: u64,
    },
    /// The total crossed a round number (10, 25, 50, 100, 250…). Fires once per mod and step.
    Milestone { metric: Metric },
    /// The counter of a video went up since the previous reading. Fires every time.
    VideoActivity { counter: VideoCounter },
    /// The counter of a video crossed `value`. Fires once per video.
    VideoTotalReached {
        counter: VideoCounter,
        #[ts(type = "number")]
        value: u64,
    },
    /// Same steps as `Milestone`, once per video and step.
    VideoMilestone { counter: VideoCounter },
}

/// `mod_uid` is `None` when the rule watches every mod of the account, or every followed video.
/// Otherwise, a rule about videos watches those linked to that mod.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AlertRuleDraft {
    pub mod_uid: Option<String>,
    pub trigger: AlertTrigger,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AlertRule {
    #[ts(type = "number")]
    pub id: i64,
    /// `null` when the rule watches every mod of the account.
    #[serde(rename = "mod")]
    pub reference: Option<ModRef>,
    pub trigger: AlertTrigger,
    pub enabled: bool,
}
