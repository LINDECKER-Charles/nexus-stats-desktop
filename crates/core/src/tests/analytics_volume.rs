//! Figures that must agree with each other whatever the volume, and the time they take.

use std::path::Path;
use std::time::Instant;

use jiff::Timestamp;
use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;
use rusqlite::Connection;

use super::support::{account, at, day};
use crate::clock::{Clock, start_of_day};
use crate::domain::{Analytics, AnalyticsPeriod, AnalyticsQuery, AnalyticsScope};
use crate::queries;
use crate::storage::{self, Database, Schema};

struct Noon;

impl Clock for Noon {
    fn now(&self) -> Timestamp {
        at("2026-03-10T12:00:00Z")
    }

    fn day_of(&self, instant: Timestamp) -> Date {
        instant.to_zoned_datetime(TimeZone::system()).date()
    }

    fn time_of(&self, instant: Timestamp) -> Time {
        instant.to_zoned_datetime(TimeZone::system()).time()
    }

    fn start_of(&self, day: Date) -> Timestamp {
        start_of_day(TimeZone::system(), day)
    }
}

const FILL: &str = "
    CREATE TEMP TABLE numbers AS WITH RECURSIVE n (i) AS (
        SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 100000
    ) SELECT i FROM n;
    INSERT INTO mods SELECT 'mod-' || i, 'Mod ' || i, 'Game ' || (i % 7), '', NULL,
        'Category ' || (i % 5), '1.0', 0, unixepoch('2026-03-10') - 86400 * (:days + 30 + i * 9),
        unixepoch('2026-03-10') - 86400 * (i % 25), 10000 + i * 731, 40, NULL, NULL, 40, NULL,
        NULL, 0
    FROM numbers WHERE i < :mods;
    INSERT INTO daily_stats SELECT m.uid, date('2026-03-10', -d.i || ' days'),
        CASE WHEN d.i + 1 < :days THEN date('2026-03-10', -(d.i + 1) || ' days') END,
        100000 - d.i * 10, 100000 - d.i * 10 + (d.i * 7 + m.rowid) % 10, 40
    FROM mods m, numbers d WHERE d.i < :days;
    INSERT OR IGNORE INTO endorsements SELECT 'mod-' || (i * 7919 % :mods), i * 31 % 40009,
        'Member', NULL, unixepoch('2026-03-10 12:00') - i * 104729 % (86400 * :days)
    FROM numbers WHERE i < :endorsements;
    INSERT INTO activity (id, occurred_at, read, mod_uid, category, kind) SELECT NULL, unixepoch('2026-03-10') - 86400 * i, 1,
        'mod-' || (i * 13 % :mods), 'mod', '{\"type\":\"modUpdated\",\"version\":\"2.' || i || '\"}'
    FROM numbers WHERE i < :days;";

/// An account followed every day, with everything known.
fn fill(conn: &Connection, mods: u32, days: u32, endorsements: u32) {
    storage::account::insert(conn, &account(101, "Some Author")).unwrap();
    storage::account::mark_synced(conn, Noon.now()).unwrap();
    let script = FILL
        .replace(":mods", &mods.to_string())
        .replace(":days", &days.to_string())
        .replace(":endorsements", &endorsements.to_string());
    conn.execute_batch(&script).unwrap();
}

async fn load(db: &Database, period: AnalyticsPeriod, scope: AnalyticsScope) -> Analytics {
    let query = AnalyticsQuery { period, scope };
    db.read(move |conn| queries::analytics::load(conn, &Noon, &query))
        .await
        .unwrap()
}

/// Every part of the screen adds up to the headline figures.
fn assert_consistent(result: &Analytics) {
    let downloads = result.summary.downloads.value;
    let endorsements = result.summary.endorsements.value;
    let count = |total: i64| i32::try_from(total).map(f64::from).ok();
    for series in &result.series {
        let points = &series.points;
        assert_eq!(points[0].range.first, result.range.first);
        assert_eq!(points[points.len() - 1].range.last, result.range.last);
        let gained = |of: fn(&crate::domain::SeriesPoint) -> crate::domain::PointGain| {
            let total = points.iter().filter_map(|point| of(point).gained).sum();
            let last = points.iter().rev().find_map(|point| of(point).cumulative);
            assert_eq!(last, Some(total));
            count(total)
        };
        assert_eq!(gained(|point| point.downloads), downloads);
        assert_eq!(gained(|point| point.endorsements), endorsements);
    }
    let of_mods = result.mods.iter().filter_map(|row| row.downloads_gained);
    assert_eq!(count(of_mods.sum()), downloads);
    let given: u32 = result
        .mods
        .iter()
        .filter_map(|row| row.endorsements_gained)
        .sum();
    assert_eq!(count(given.into()), endorsements);
    for parts in [&result.timing.weekdays, &result.timing.hours] {
        let total: u32 = parts.as_ref().unwrap().iter().sum();
        assert_eq!(count(total.into()), endorsements);
    }
}

fn open(database: &Path) -> Database {
    Database::new(storage::connect(database, Schema::Profile).unwrap())
}

#[tokio::test]
async fn every_part_adds_up() {
    let directory = tempfile::tempdir().unwrap();
    let db = open(&directory.path().join("test.db"));
    db.write(|tx| {
        fill(tx, 12, 200, 900);
        Ok(())
    })
    .await
    .unwrap();
    let custom = AnalyticsPeriod::Custom {
        first: day("2025-10-20"),
        last: day("2025-11-20"),
    };
    let scopes = [
        AnalyticsScope::All,
        AnalyticsScope::Game {
            name: "Game 1".to_owned(),
        },
        AnalyticsScope::Mods {
            uids: vec!["mod-3".to_owned()],
        },
    ];
    for period in [
        AnalyticsPeriod::Days { count: 7 },
        AnalyticsPeriod::Days { count: 90 },
        custom,
    ] {
        for scope in &scopes {
            let result = load(&db, period, scope.clone()).await;
            assert_consistent(&result);
            assert!(result.summary.downloads.change.is_some());
        }
    }
}

/// `cargo test --release -p nexus-stats-core -- --ignored --nocapture volume`
#[tokio::test]
#[ignore = "measures time on a large history"]
async fn a_large_history_loads_quickly() {
    let directory = tempfile::tempdir().unwrap();
    let db = open(&directory.path().join("test.db"));
    db.write(|tx| {
        fill(tx, 300, 730, 50_000);
        Ok(())
    })
    .await
    .unwrap();
    for period in [
        AnalyticsPeriod::Days { count: 30 },
        AnalyticsPeriod::Year,
        AnalyticsPeriod::All,
    ] {
        load(&db, period, AnalyticsScope::All).await;
        let start = Instant::now();
        let result = load(&db, period, AnalyticsScope::All).await;
        let elapsed = start.elapsed();
        let size = serde_json::to_string(&result).unwrap().len();
        println!("{period:?}: {elapsed:?}, {size} bytes");
        assert_consistent(&result);
    }
}
