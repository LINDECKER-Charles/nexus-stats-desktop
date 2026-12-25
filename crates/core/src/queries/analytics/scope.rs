use jiff::Timestamp;
use jiff::civil::Date;
use rusqlite::{Connection, Row};

use crate::clock::Clock;
use crate::domain::{AnalyticsScope, ModRef};
use crate::error::CoreResult;
use crate::storage::convert::{count, instant, optional_day, optional_instant, to_json};
use crate::storage::mods::reference_from_row;

/// Everything the screen needs to know about a mod, read once.
#[derive(Debug, Clone)]
pub struct ScopedMod {
    pub reference: ModRef,
    pub category: Option<String>,
    pub created_at: Timestamp,
    pub created_on: Date,
    pub updated_on: Date,
    pub downloads: u64,
    pub endorsements: u32,
    pub archived_on: Option<Date>,
    /// Its endorsements were read, and the counter did not move since.
    pub endorsements_read: bool,
    /// `None` when all of its endorsements are known, provided they were read.
    pub endorsements_from: Option<Timestamp>,
}

impl ScopedMod {
    pub fn uid(&self) -> &str {
        &self.reference.uid
    }

    pub fn counts_on(&self, day: Date) -> bool {
        self.archived_on.is_none_or(|archived| archived > day)
    }

    /// Whether reading its older endorsements is still possible and useful.
    pub const fn can_be_completed(&self) -> bool {
        self.archived_on.is_none() && self.endorsements_from.is_some()
    }
}

/// The mods to add up. One that left the public list counts until that day, as on the dashboard.
#[derive(Debug, Clone)]
pub struct Scope {
    /// Most downloaded first.
    pub mods: Vec<ScopedMod>,
    /// Identifiers as a JSON array, for `json_each`: one query whatever the number of mods.
    pub uids: String,
}

impl Scope {
    pub fn load(conn: &Connection, clock: &dyn Clock, scope: &AnalyticsScope) -> CoreResult<Self> {
        let mods: Vec<ScopedMod> = conn
            .prepare_cached("SELECT * FROM mods ORDER BY downloads DESC, name, uid")?
            .query_map([], |row| from_row(row, clock))?
            .collect::<rusqlite::Result<_>>()?;
        let mods: Vec<ScopedMod> = mods
            .into_iter()
            .filter(|item| match scope {
                AnalyticsScope::All => true,
                AnalyticsScope::Game { name } => item.reference.game_name == *name,
                AnalyticsScope::Mods { uids } => uids.contains(&item.reference.uid),
            })
            .collect();
        let uids = to_json(&mods.iter().map(ScopedMod::uid).collect::<Vec<_>>())?;
        Ok(Self { mods, uids })
    }

    pub fn index_of(&self, uid: &str) -> Option<usize> {
        self.mods.iter().position(|item| item.uid() == uid)
    }
}

fn from_row(row: &Row<'_>, clock: &dyn Clock) -> rusqlite::Result<ScopedMod> {
    let created_at = instant(row, "created_at")?;
    let endorsements: u32 = row.get("endorsements")?;
    let synced_count: Option<u32> = row.get("endorsements_synced_count")?;
    Ok(ScopedMod {
        reference: reference_from_row(row)?,
        category: row.get("category")?,
        created_at,
        created_on: clock.day_of(created_at),
        updated_on: clock.day_of(instant(row, "updated_at")?),
        downloads: count(row, "downloads")?,
        endorsements,
        archived_on: optional_day(row, "archived_on")?,
        endorsements_read: synced_count == Some(endorsements),
        endorsements_from: optional_instant(row, "endorsements_covered_from")?,
    })
}
