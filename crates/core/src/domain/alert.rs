use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::ModRef;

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
}

/// `mod_uid` is `None` when the rule watches every mod of the account.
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
