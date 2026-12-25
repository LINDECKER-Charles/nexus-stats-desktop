//! Releases and updates.

use std::collections::BTreeMap;

use jiff::ToSpan;
use jiff::civil::Date;
use rusqlite::{Connection, named_params};

use super::range::days_between;
use super::scope::Scope;
use crate::clock::Clock;
use crate::domain::{ActivityKind, DayRange, ModEvent, ModEventKind};
use crate::error::CoreResult;
use crate::storage::convert::{instant, json};

/// Oldest first.
pub struct Events {
    updates: Vec<Update>,
}

/// The last update of a mod on a given day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Update {
    pub day: Date,
    /// Position of the mod in the scope.
    pub mod_index: usize,
    pub version: Option<String>,
}

impl Events {
    /// `margin` widens the range by as many days, for the updates that surround it.
    pub fn load(
        conn: &Connection,
        clock: &dyn Clock,
        scope: &Scope,
        range: DayRange,
        margin: i64,
    ) -> CoreResult<Self> {
        let wide = DayRange {
            first: range.first.saturating_sub(margin.days()),
            last: range.last.saturating_add(margin.days()),
        };
        let mut updates = recorded(conn, clock, scope, wide)?;
        for (mod_index, item) in scope.mods.iter().enumerate() {
            let known = updates.keys().any(|(day, index)| {
                *index == mod_index && days_between(*day, item.updated_on).abs() <= 1
            });
            if wide.contains(item.updated_on) && item.updated_on > item.created_on && !known {
                updates.insert((item.updated_on, mod_index), None);
            }
        }
        let updates = updates
            .into_iter()
            .map(|((day, mod_index), version)| Update {
                day,
                mod_index,
                version,
            })
            .collect();
        Ok(Self { updates })
    }

    /// Those of the margin included.
    pub fn updates(&self) -> &[Update] {
        &self.updates
    }

    pub fn within(&self, scope: &Scope, range: DayRange) -> Vec<ModEvent> {
        let event = |mod_index: usize, day, kind, version| {
            let reference = &scope.mods[mod_index].reference;
            ModEvent {
                day,
                mod_uid: reference.uid.clone(),
                mod_name: reference.name.clone(),
                kind,
                version,
            }
        };
        let releases = (0..scope.mods.len()).map(|index| {
            let day = scope.mods[index].created_on;
            event(index, day, ModEventKind::Published, None)
        });
        let updates = self.updates.iter().map(|update| {
            let version = update.version.clone();
            event(update.mod_index, update.day, ModEventKind::Updated, version)
        });
        let mut events: Vec<ModEvent> = releases
            .chain(updates)
            .filter(|event| range.contains(event.day))
            .collect();
        events.sort_by_key(|event| event.day);
        events
    }
}

type Recorded = BTreeMap<(Date, usize), Option<String>>;

/// Updates seen while the account was tracked, the only ones whose version is known.
fn recorded(
    conn: &Connection,
    clock: &dyn Clock,
    scope: &Scope,
    range: DayRange,
) -> CoreResult<Recorded> {
    let mut statement = conn.prepare_cached(
        "SELECT mod_uid, occurred_at, kind FROM activity
         WHERE category = 'mod' AND occurred_at >= :start AND occurred_at < :end
         ORDER BY occurred_at, id",
    )?;
    let rows = statement.query_map(
        named_params! {
            ":start": clock.start_of(range.first).as_second(),
            ":end": clock.bounds_of(range.last).end.as_second(),
        },
        |row| {
            Ok((
                row.get::<_, String>("mod_uid")?,
                instant(row, "occurred_at")?,
                json::<ActivityKind>(row, "kind")?,
            ))
        },
    )?;
    let mut updates = BTreeMap::new();
    for row in rows {
        let (uid, occurred_at, kind) = row?;
        if let (Some(mod_index), ActivityKind::ModUpdated { version }) =
            (scope.index_of(&uid), kind)
        {
            updates.insert((clock.day_of(occurred_at), mod_index), Some(version));
        }
    }
    Ok(updates)
}
