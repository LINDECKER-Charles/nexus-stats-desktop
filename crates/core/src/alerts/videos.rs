//! Rules about the videos. A counter is announced as the platform gave it, next to its former value:
//! no difference is ever computed.

use super::{FiredLog, FiringKey, Rule, crosses, step_crossed};
use crate::domain::{AlertTrigger, PreviousReading, VideoCounter, VideoCounts};

/// Counters at the previous reading. `None` when it did not give one, or when there was no reading.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PreviousCounts {
    pub views: Option<PreviousReading>,
    pub likes: Option<PreviousReading>,
    pub comments: Option<PreviousReading>,
}

impl PreviousCounts {
    const fn get(&self, counter: VideoCounter) -> Option<PreviousReading> {
        match counter {
            VideoCounter::Views => self.views,
            VideoCounter::Likes => self.likes,
            VideoCounter::Comments => self.comments,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoObservation {
    pub video_id: i64,
    /// Mods the video is linked to.
    pub mod_uids: Vec<String>,
    pub before: PreviousCounts,
    /// `before`, where a counter that was not given has its last known value.
    pub known: PreviousCounts,
    pub after: VideoCounts,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoFiring {
    pub rule_id: i64,
    pub video_id: i64,
    /// `None` for a rule that may fire again.
    pub key: Option<FiringKey>,
    pub trigger: AlertTrigger,
    /// Value of the counter, whatever the total or the step that was crossed.
    pub value: u64,
    pub previous: PreviousReading,
}

/// Rules that fire for the observed videos. Those about mods never do.
pub fn evaluate_videos(
    rules: &[Rule],
    observations: &[VideoObservation],
    fired: &FiredLog<i64>,
) -> Vec<VideoFiring> {
    observations
        .iter()
        .flat_map(|observation| {
            rules
                .iter()
                .filter(|rule| watches(rule, observation))
                .filter_map(|rule| evaluate_rule(rule, observation, fired))
        })
        .collect()
}

fn watches(rule: &Rule, observation: &VideoObservation) -> bool {
    let is_linked = |uid: &String| observation.mod_uids.contains(uid);
    rule.enabled && rule.mod_uid.as_ref().is_none_or(is_linked)
}

fn evaluate_rule(
    rule: &Rule,
    observation: &VideoObservation,
    fired: &FiredLog<i64>,
) -> Option<VideoFiring> {
    let counter = match rule.trigger {
        AlertTrigger::VideoActivity { counter }
        | AlertTrigger::VideoTotalReached { counter, .. }
        | AlertTrigger::VideoMilestone { counter } => counter,
        AlertTrigger::NewEndorsement
        | AlertTrigger::DailyGain { .. }
        | AlertTrigger::TotalReached { .. }
        | AlertTrigger::Milestone { .. } => return None,
    };
    let previous = match rule.trigger {
        AlertTrigger::VideoActivity { .. } => observation.before.get(counter)?,
        // Crossed while the counter was hidden, a total would never be announced.
        _ => observation.known.get(counter)?,
    };
    let (before, after) = (previous.value, observation.after.get(counter)?);
    let key = match rule.trigger {
        AlertTrigger::VideoTotalReached { value, .. } => {
            Some(crosses(before, after, value).then_some(FiringKey::Total)?)
        }
        AlertTrigger::VideoMilestone { .. } => Some(FiringKey::Step(step_crossed(before, after)?)),
        _ => (before < after).then_some(None)?,
    };
    let is_repeated = key.is_some_and(|key| fired.covers(rule.id, observation.video_id, key));
    (!is_repeated).then(|| VideoFiring {
        rule_id: rule.id,
        video_id: observation.video_id,
        key,
        trigger: rule.trigger.clone(),
        value: after,
        previous,
    })
}
