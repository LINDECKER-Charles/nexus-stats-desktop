//! One row per mod, and how the figures split between them.

use std::cmp::Reverse;
use std::collections::HashMap;

use jiff::{SpanRound, Timestamp, Unit};

use super::coverage::Coverage;
use super::downloads::ModGain;
use super::endorsements::Endorsements;
use super::figures::{endorsement_rate, number, ratio, signed};
use super::range::days_between;
use super::scope::{Scope, ScopedMod};
use crate::clock::Clock;
use crate::domain::{
    Breakdown, BreakdownDimension, BreakdownMeasure, BreakdownOthers, BreakdownSlice, DayRange,
    ModAnalytics,
};

const MAX_SLICES: usize = 8;

/// Most downloaded first. Leaves out the mods that were no longer public when the range started.
pub fn rows(
    clock: &dyn Clock,
    scope: &Scope,
    range: DayRange,
    gains: &HashMap<String, ModGain>,
    endorsements: &Endorsements,
    coverage: &Coverage,
) -> Vec<ModAnalytics> {
    let mut endorsed = vec![0_u32; scope.mods.len()];
    let known = coverage.known;
    for item in known.map_or(&[][..], |known| endorsements.within(known)) {
        endorsed[item.mod_index] += 1;
    }
    let concerned = || scope.mods.iter().enumerate();
    let concerned = || concerned().filter(|(_, item)| item.counts_on(range.first));
    let total: i64 = concerned().map(|(_, item)| signed(item.downloads)).sum();
    concerned()
        .map(|(index, item)| {
            let gain = gains.get(item.uid());
            let is_known = known.is_some() && coverage.includes(index);
            ModAnalytics {
                downloads_gained: gain.and_then(|gain| gain.gained),
                downloads_since: gain.and_then(|gain| gain.since(range)),
                known_from: gain
                    .and_then(|gain| gain.known_from)
                    .filter(|day| *day > range.first),
                endorsements_gained: is_known.then_some(endorsed[index]),
                total_share: (total > 0).then(|| ratio(signed(item.downloads), total)),
                ..lifetime(clock, item)
            }
        })
        .collect()
}

/// What does not depend on the period.
fn lifetime(clock: &dyn Clock, item: &ScopedMod) -> ModAnalytics {
    // The counters of a mod that left the public list stopped that day.
    let last = item.archived_on.unwrap_or_else(|| clock.today());
    let until = item
        .archived_on
        .map_or_else(|| clock.now(), |day| clock.start_of(day));
    ModAnalytics {
        reference: item.reference.clone(),
        category: item.category.clone(),
        archived: item.archived_on.is_some(),
        created_at: item.created_at,
        age_days: u32::try_from(days_between(item.created_on, last)).unwrap_or(0),
        downloads_gained: None,
        downloads_since: None,
        known_from: None,
        endorsements_gained: None,
        downloads_total: item.downloads,
        endorsements_total: item.endorsements,
        total_share: None,
        endorsement_rate: endorsement_rate(item.endorsements.into(), signed(item.downloads)),
        downloads_per_day: number(signed(item.downloads)) / elapsed_days(item.created_at, until),
    }
}

/// At least one: the rhythm of a mod released an hour ago is not worth multiplying by 24.
fn elapsed_days(from: Timestamp, to: Timestamp) -> f64 {
    let whole_hours = from
        .until(to)
        .and_then(|span| span.round(SpanRound::new().largest(Unit::Hour).smallest(Unit::Hour)))
        .map_or(0, |span| i64::from(span.get_hours()));
    ratio(whole_hours, 24).max(1.0)
}

pub fn breakdowns(rows: &[ModAnalytics]) -> Vec<Breakdown> {
    let mut breakdowns = Vec::with_capacity(9);
    for dimension in [
        BreakdownDimension::Mod,
        BreakdownDimension::Game,
        BreakdownDimension::Category,
    ] {
        for measure in [
            BreakdownMeasure::DownloadsGained,
            BreakdownMeasure::EndorsementsGained,
            BreakdownMeasure::DownloadsTotal,
        ] {
            breakdowns.push(breakdown(rows, dimension, measure));
        }
    }
    breakdowns
}

fn breakdown(
    rows: &[ModAnalytics],
    dimension: BreakdownDimension,
    measure: BreakdownMeasure,
) -> Breakdown {
    // Mods are told apart by their identifier: two of them can bear the same name.
    let mut groups: HashMap<Option<&str>, (Option<&str>, i64)> = HashMap::new();
    for row in rows {
        let reference = &row.reference;
        let (key, label) = match dimension {
            BreakdownDimension::Mod => (Some(&*reference.uid), Some(&*reference.name)),
            BreakdownDimension::Game => (Some(&*reference.game_name), Some(&*reference.game_name)),
            BreakdownDimension::Category => (row.category.as_deref(), row.category.as_deref()),
        };
        let value = match measure {
            BreakdownMeasure::DownloadsGained => row.downloads_gained.unwrap_or(0),
            BreakdownMeasure::EndorsementsGained => row.endorsements_gained.unwrap_or(0).into(),
            BreakdownMeasure::DownloadsTotal => signed(row.downloads_total),
        };
        groups.entry(key).or_insert((label, 0)).1 += value;
    }
    let mut groups: Vec<(Option<&str>, i64)> = groups
        .into_values()
        .filter(|(_, value)| *value > 0)
        .collect();
    groups.sort_unstable_by_key(|(label, value)| (Reverse(*value), *label));
    let whole: i64 = groups.iter().map(|(_, value)| value).sum();
    // A single entry behind the line would be hidden for nothing.
    let shown = if groups.len() == MAX_SLICES + 1 {
        groups.len()
    } else {
        groups.len().min(MAX_SLICES)
    };
    let others: i64 = groups[shown..].iter().map(|(_, value)| value).sum();
    Breakdown {
        dimension,
        measure,
        slices: groups[..shown]
            .iter()
            .map(|(label, value)| BreakdownSlice {
                label: label.map(str::to_owned),
                value: *value,
                share: ratio(*value, whole),
            })
            .collect(),
        others: (shown < groups.len()).then(|| BreakdownOthers {
            count: u32::try_from(groups.len() - shown).unwrap_or(u32::MAX),
            value: others,
            share: ratio(others, whole),
        }),
    }
}
