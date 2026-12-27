//! Alert rule engine. Pure: it decides what fires from what was observed and what already fired.

mod milestone;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};

use jiff::civil::Date;

use crate::days;
use crate::domain::{AlertTrigger, Metric};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub id: i64,
    /// `None` watches every mod.
    pub mod_uid: Option<String>,
    pub trigger: AlertTrigger,
    pub enabled: bool,
}

impl Rule {
    fn watches(&self, mod_uid: &str) -> bool {
        self.enabled && self.mod_uid.as_deref().is_none_or(|uid| uid == mod_uid)
    }
}

/// Evolution of one counter between two synchronisations and within the day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CounterChange {
    pub before: u64,
    pub after: u64,
    pub gained_today: i64,
    /// Day the gain is counted from, when known.
    pub baseline_day: Option<Date>,
}

/// A mod whose previous counters are known: a first observation has nothing to be compared with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    pub mod_uid: String,
    pub downloads: CounterChange,
    pub endorsements: CounterChange,
}

impl Observation {
    const fn of(&self, metric: Metric) -> &CounterChange {
        match metric {
            Metric::Downloads => &self.downloads,
            Metric::Endorsements => &self.endorsements,
        }
    }
}

/// Identifies what a rule announced about a mod, so it is announced once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FiringKey {
    Day(Date),
    Total,
    Step(u64),
}

impl FiringKey {
    pub fn encode(self) -> String {
        match self {
            Self::Day(day) => format!("day:{day}"),
            Self::Total => "total".to_owned(),
            Self::Step(step) => format!("step:{step}"),
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text.split_once(':') {
            Some(("day", day)) => day.parse().ok().map(Self::Day),
            Some(("step", step)) => step.parse().ok().map(Self::Step),
            None if text == "total" => Some(Self::Total),
            _ => None,
        }
    }
}

/// What rules already announced, by rule and mod.
#[derive(Debug, Clone, Default)]
pub struct FiredLog(HashMap<(i64, String), HashSet<FiringKey>>);

impl FiredLog {
    pub fn insert(&mut self, rule_id: i64, mod_uid: String, key: FiringKey) {
        self.0.entry((rule_id, mod_uid)).or_default().insert(key);
    }

    fn of(&self, rule_id: i64, mod_uid: &str) -> impl Iterator<Item = FiringKey> {
        self.0
            .get(&(rule_id, mod_uid.to_owned()))
            .into_iter()
            .flatten()
            .copied()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Firing {
    pub rule_id: i64,
    pub mod_uid: String,
    pub key: FiringKey,
    pub trigger: AlertTrigger,
    /// The gain of the day, or the total that was crossed.
    pub value: u64,
    /// Set when the gain spans several days.
    pub since: Option<Date>,
}

/// Rules that fire for the observed mods. `NewEndorsement` never does, see
/// [`announces_endorsements`], nor do the rules about videos.
pub fn evaluate(
    rules: &[Rule],
    observations: &[Observation],
    fired: &FiredLog,
    today: Date,
) -> Vec<Firing> {
    observations
        .iter()
        .flat_map(|observation| {
            rules
                .iter()
                .filter(|rule| rule.watches(&observation.mod_uid))
                .filter_map(|rule| evaluate_rule(rule, observation, fired, today))
        })
        .collect()
}

/// Whether new endorsements of the mod deserve a notification.
pub fn announces_endorsements(rules: &[Rule], mod_uid: &str) -> bool {
    rules
        .iter()
        .any(|rule| rule.trigger == AlertTrigger::NewEndorsement && rule.watches(mod_uid))
}

struct Outcome {
    key: FiringKey,
    value: u64,
    since: Option<Date>,
}

fn evaluate_rule(
    rule: &Rule,
    observation: &Observation,
    fired: &FiredLog,
    today: Date,
) -> Option<Firing> {
    let outcome = match &rule.trigger {
        AlertTrigger::NewEndorsement
        | AlertTrigger::VideoActivity { .. }
        | AlertTrigger::VideoTotalReached { .. }
        | AlertTrigger::VideoMilestone { .. } => None,
        AlertTrigger::DailyGain { metric, threshold } => {
            daily_gain(observation.of(*metric), *threshold, today)
        }
        AlertTrigger::TotalReached { metric, value } => {
            total_reached(observation.of(*metric), *value)
        }
        AlertTrigger::Milestone { metric } => milestone_reached(observation.of(*metric)),
    }?;
    let repeated = fired
        .of(rule.id, &observation.mod_uid)
        .any(|key| covers(key, outcome.key));
    (!repeated).then(|| Firing {
        rule_id: rule.id,
        mod_uid: observation.mod_uid.clone(),
        key: outcome.key,
        trigger: rule.trigger.clone(),
        value: outcome.value,
        since: outcome.since,
    })
}

/// A higher milestone covers the lower ones: a counter that drops and climbs back stays silent.
fn covers(fired: FiringKey, candidate: FiringKey) -> bool {
    match (fired, candidate) {
        (FiringKey::Step(fired), FiringKey::Step(candidate)) => fired >= candidate,
        _ => fired == candidate,
    }
}

fn daily_gain(change: &CounterChange, threshold: u64, today: Date) -> Option<Outcome> {
    let gained = u64::try_from(change.gained_today).ok()?;
    (gained >= threshold.max(1)).then(|| Outcome {
        key: FiringKey::Day(today),
        value: gained,
        since: days::gap_before(today, change.baseline_day),
    })
}

fn total_reached(change: &CounterChange, value: u64) -> Option<Outcome> {
    (change.before < value && value <= change.after).then_some(Outcome {
        key: FiringKey::Total,
        value,
        since: None,
    })
}

fn milestone_reached(change: &CounterChange) -> Option<Outcome> {
    let step = milestone::highest_reached(change.after)?;
    (change.before < step).then_some(Outcome {
        key: FiringKey::Step(step),
        value: step,
        since: None,
    })
}
