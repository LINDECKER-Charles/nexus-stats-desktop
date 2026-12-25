use jiff::Timestamp;
use rusqlite::{Connection, Row, named_params};

use super::convert::{instant, json, to_json};
use super::mods;
use crate::domain::{ActivityFilter, ActivityItem, ActivityKind, ModRef};
use crate::error::{CoreError, CoreResult};

/// Position after the last item of a page, in the order of the feed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivityCursor {
    occurred_at: i64,
    id: i64,
}

impl ActivityCursor {
    pub fn after(item: &ActivityItem) -> Self {
        Self {
            occurred_at: item.occurred_at.as_second(),
            id: item.id,
        }
    }

    pub fn parse(text: &str) -> CoreResult<Self> {
        text.split_once('_')
            .and_then(|(occurred_at, id)| {
                Some(Self {
                    occurred_at: occurred_at.parse().ok()?,
                    id: id.parse().ok()?,
                })
            })
            .ok_or_else(|| CoreError::InvalidInput("malformed activity cursor".to_owned()))
    }

    pub fn encode(self) -> String {
        format!("{}_{}", self.occurred_at, self.id)
    }
}

pub fn insert(
    conn: &Connection,
    reference: &ModRef,
    occurred_at: Timestamp,
    read: bool,
    kind: ActivityKind,
) -> CoreResult<ActivityItem> {
    conn.prepare_cached(
        "INSERT INTO activity (occurred_at, read, mod_uid, category, kind)
         VALUES (?1, ?2, ?3, ?4, ?5)",
    )?
    .execute((
        occurred_at.as_second(),
        read,
        &reference.uid,
        category(&kind),
        to_json(&kind)?,
    ))?;
    Ok(ActivityItem {
        id: conn.last_insert_rowid(),
        occurred_at,
        read,
        reference: reference.clone(),
        kind,
    })
}

/// Most recent first.
pub fn list(
    conn: &Connection,
    filter: ActivityFilter,
    after: Option<ActivityCursor>,
    limit: usize,
) -> CoreResult<Vec<ActivityItem>> {
    let mut statement = conn.prepare_cached(
        "SELECT a.id, a.occurred_at, a.read, a.kind,
                m.uid, m.name, m.game_name, m.url, m.thumbnail_url, m.adult_content
         FROM activity a JOIN mods m ON m.uid = a.mod_uid
         WHERE (:category IS NULL OR a.category = :category)
           AND (:id IS NULL OR (a.occurred_at, a.id) < (:occurred_at, :id))
         ORDER BY a.occurred_at DESC, a.id DESC
         LIMIT :limit",
    )?;
    let rows = statement.query_map(
        named_params! {
            ":category": category_of(filter),
            ":occurred_at": after.map(|cursor| cursor.occurred_at),
            ":id": after.map(|cursor| cursor.id),
            ":limit": i64::try_from(limit).unwrap_or(i64::MAX),
        },
        item_from_row,
    )?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn count_unread(conn: &Connection) -> CoreResult<u32> {
    Ok(conn
        .prepare_cached("SELECT COUNT(*) FROM activity WHERE read = 0")?
        .query_row([], |row| row.get(0))?)
}

pub fn mark_read(conn: &Connection) -> CoreResult<()> {
    conn.execute("UPDATE activity SET read = 1 WHERE read = 0", [])?;
    Ok(())
}

fn category(kind: &ActivityKind) -> &'static str {
    match kind {
        ActivityKind::Endorsement { .. } => "endorsement",
        ActivityKind::ModPublished | ActivityKind::ModUpdated { .. } => "mod",
        ActivityKind::AlertTriggered { .. } => "alert",
    }
}

fn category_of(filter: ActivityFilter) -> Option<&'static str> {
    match filter {
        ActivityFilter::All => None,
        ActivityFilter::Endorsements => Some("endorsement"),
        ActivityFilter::Mods => Some("mod"),
        ActivityFilter::Alerts => Some("alert"),
    }
}

fn item_from_row(row: &Row<'_>) -> rusqlite::Result<ActivityItem> {
    Ok(ActivityItem {
        id: row.get("id")?,
        occurred_at: instant(row, "occurred_at")?,
        read: row.get("read")?,
        reference: mods::reference_from_row(row)?,
        kind: json(row, "kind")?,
    })
}
