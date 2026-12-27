use jiff::civil::Date;
use rusqlite::{Connection, OptionalExtension, Row};

use super::convert::{json, to_json};
use super::mods;
use crate::alerts::{FiredLog, Firing, FiringKey, Rule};
use crate::domain::{AlertRule, AlertRuleDraft, AlertTrigger, Metric, VideoCounter};
use crate::error::{CoreError, CoreResult};

const MOD_TRIGGERS: [AlertTrigger; 3] = [
    AlertTrigger::NewEndorsement,
    AlertTrigger::Milestone {
        metric: Metric::Downloads,
    },
    AlertTrigger::Milestone {
        metric: Metric::Endorsements,
    },
];

/// Silent as long as no video is followed. Migration 4 gives them to the older profiles.
pub const VIDEO_TRIGGERS: [AlertTrigger; 2] = [
    AlertTrigger::VideoActivity {
        counter: VideoCounter::Likes,
    },
    AlertTrigger::VideoActivity {
        counter: VideoCounter::Comments,
    },
];

pub fn insert_defaults(conn: &Connection) -> CoreResult<()> {
    for trigger in MOD_TRIGGERS.into_iter().chain(VIDEO_TRIGGERS) {
        insert(
            conn,
            &AlertRuleDraft {
                mod_uid: None,
                trigger,
                enabled: true,
            },
        )?;
    }
    Ok(())
}

pub fn insert(conn: &Connection, draft: &AlertRuleDraft) -> CoreResult<i64> {
    conn.execute(
        "INSERT INTO alert_rules (mod_uid, trigger, enabled) VALUES (?1, ?2, ?3)",
        (&draft.mod_uid, to_json(&draft.trigger)?, draft.enabled),
    )?;
    Ok(conn.last_insert_rowid())
}

/// A rule that watches something else starts afresh: what it already announced is forgotten.
/// Turning it off and on again does not repeat anything.
pub fn replace(conn: &Connection, id: i64, draft: &AlertRuleDraft) -> CoreResult<()> {
    let current = conn
        .prepare_cached("SELECT * FROM alert_rules WHERE id = ?1")?
        .query_row([id], rule_from_row)
        .optional()?
        .ok_or_else(|| CoreError::InvalidInput(format!("no alert rule {id}")))?;
    conn.execute(
        "UPDATE alert_rules SET mod_uid = ?2, trigger = ?3, enabled = ?4 WHERE id = ?1",
        (id, &draft.mod_uid, to_json(&draft.trigger)?, draft.enabled),
    )?;
    if (&current.mod_uid, &current.trigger) != (&draft.mod_uid, &draft.trigger) {
        conn.execute("DELETE FROM alert_firings WHERE rule_id = ?1", [id])?;
    }
    Ok(())
}

pub fn delete(conn: &Connection, id: i64) -> CoreResult<()> {
    conn.execute("DELETE FROM alert_rules WHERE id = ?1", [id])?;
    Ok(())
}

pub fn rules(conn: &Connection) -> CoreResult<Vec<Rule>> {
    let mut statement = conn.prepare_cached("SELECT * FROM alert_rules ORDER BY id")?;
    let rows = statement.query_map([], rule_from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn list(conn: &Connection) -> CoreResult<Vec<AlertRule>> {
    rules(conn)?
        .into_iter()
        .map(|rule| {
            let reference = match &rule.mod_uid {
                Some(uid) => mods::reference(conn, uid)?,
                None => None,
            };
            Ok(AlertRule {
                id: rule.id,
                reference,
                trigger: rule.trigger,
                enabled: rule.enabled,
            })
        })
        .collect()
}

pub fn fired(conn: &Connection) -> CoreResult<FiredLog> {
    let mut statement = conn.prepare_cached("SELECT rule_id, mod_uid, key FROM alert_firings")?;
    let rows = statement.query_map([], |row| {
        let key: String = row.get("key")?;
        Ok((row.get("rule_id")?, row.get("mod_uid")?, key))
    })?;
    let mut log = FiredLog::default();
    for row in rows {
        let (rule_id, mod_uid, key): (i64, String, String) = row?;
        if let Some(key) = FiringKey::parse(&key) {
            log.insert(rule_id, mod_uid, key);
        }
    }
    Ok(log)
}

pub fn record(conn: &Connection, firing: &Firing) -> CoreResult<()> {
    conn.prepare_cached(
        "INSERT OR IGNORE INTO alert_firings (rule_id, mod_uid, key) VALUES (?1, ?2, ?3)",
    )?
    .execute((firing.rule_id, &firing.mod_uid, firing.key.encode()))?;
    Ok(())
}

/// Daily rules never need to remember older days.
pub fn forget_days_before(conn: &Connection, day: Date) -> CoreResult<()> {
    conn.execute(
        "DELETE FROM alert_firings WHERE key LIKE 'day:%' AND key < ?1",
        [FiringKey::Day(day).encode()],
    )?;
    Ok(())
}

fn rule_from_row(row: &Row<'_>) -> rusqlite::Result<Rule> {
    Ok(Rule {
        id: row.get("id")?,
        mod_uid: row.get("mod_uid")?,
        trigger: json(row, "trigger")?,
        enabled: row.get("enabled")?,
    })
}
