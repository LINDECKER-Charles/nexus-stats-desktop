use jiff::ToSpan;

use super::fake_api::HISTORY_PAGE;
use super::support::{AUTHOR, OTHER_AUTHOR, World, at};
use crate::domain::{ActivityFilter, DayPoint, MonthPoint};
use crate::error::CoreError;
use crate::sync::BackfillOutcome;

const NOW: &str = "2026-03-10T12:00:00Z";
const PER_DAY: usize = 4;
const DAYS: usize = 80;
const BUDGET: u32 = 20;

/// Months counted from January 2020, oldest first.
fn months(count: i32) -> Vec<MonthPoint> {
    (0..count)
        .map(|index| MonthPoint {
            year: 2020 + index / 12,
            month: u32::try_from(index % 12).unwrap() + 1,
            downloads: 10,
            unique_downloads: 5,
        })
        .collect()
}

/// A mod endorsed `PER_DAY` times a day, always twice at the same second.
fn endorsed_for_long(uid: &str) -> World {
    let world = World::new(NOW);
    {
        let mut remote = world.api.remote();
        remote.add_mod(uid, 9_000);
        let first_noon = at(NOW) - (24 * (i64::try_from(DAYS).unwrap() - 1)).hours();
        for index in 0..DAYS * PER_DAY {
            // At 01:00 then at 11:00.
            let day = i64::try_from(index / PER_DAY).unwrap();
            let hour = if index % PER_DAY < PER_DAY / 2 {
                -11
            } else {
                -1
            };
            let when = first_noon + (day * 24 + hour).hours();
            remote.endorse(uid, u32::try_from(index).unwrap() + 1, &when.to_string());
        }
    }
    world
}

async fn history(world: &World, uid: &str) -> Vec<DayPoint> {
    world.service.mod_detail(uid).await.unwrap().history
}

/// Days of `history` whose endorsements are known. Fails when one of them is not the truth.
fn exact_days(history: &[DayPoint]) -> usize {
    let first_endorsed = history.len() - DAYS;
    let known = history
        .iter()
        .enumerate()
        .filter_map(|(index, point)| point.endorsements.map(|count| (index, count)));
    known
        .map(|(index, count)| {
            let expected = if index < first_endorsed { 0 } else { PER_DAY };
            assert_eq!(count as usize, expected, "{}", history[index].day);
        })
        .count()
}

#[tokio::test]
async fn the_history_is_exact_after_every_run() {
    let world = endorsed_for_long("a");
    world.track_and_sync().await;
    let mut known = exact_days(&history(&world, "a").await);
    assert_eq!(known, 30);

    let mut runs = 0;
    while world.service.backfill(BUDGET).await.unwrap().recorded > 0 {
        let now_known = exact_days(&history(&world, "a").await);
        assert!(now_known >= known, "the history never shrinks");
        known = now_known;
        runs += 1;
    }
    assert_eq!(known, 90, "everything is known, days before included");
    let requests = (DAYS * PER_DAY).div_ceil(HISTORY_PAGE);
    assert_eq!(runs, requests.div_ceil(20), "each run is bounded");
}

#[tokio::test]
async fn a_failure_loses_nothing_and_does_not_restart() {
    let world = endorsed_for_long("a");
    world.track_and_sync().await;
    world.service.backfill(BUDGET).await.unwrap();
    world.service.backfill(BUDGET).await.unwrap();
    let known = exact_days(&history(&world, "a").await);
    let requests = world.api.remote().endorser_requests.len();

    world.api.remote().history_error = Some(|| CoreError::Network("timeout".to_owned()));
    let failed = world.service.backfill(BUDGET).await.unwrap();
    let expected = BackfillOutcome {
        requests: 1,
        ..BackfillOutcome::default()
    };
    assert_eq!(failed, expected);
    assert_eq!(exact_days(&history(&world, "a").await), known);

    world.api.remote().history_error = None;
    while world.service.backfill(BUDGET).await.unwrap().recorded > 0 {}
    assert_eq!(exact_days(&history(&world, "a").await), 90);
    let total = world.api.remote().endorser_requests.len() - requests + 40;
    assert_eq!(total, (DAYS * PER_DAY).div_ceil(HISTORY_PAGE));
}

#[tokio::test]
async fn a_refusal_ends_the_run_and_passes_the_delay_on() {
    let world = endorsed_for_long("a");
    world.track_and_sync().await;
    world.api.remote().history_error = Some(|| CoreError::RateLimited {
        retry_after_secs: Some(900),
    });
    let outcome = world.service.backfill(BUDGET).await.unwrap();
    let expected = BackfillOutcome {
        requests: 1,
        recorded: 0,
        rate_limited: true,
        retry_after_secs: Some(900),
    };
    assert_eq!(outcome, expected);
}

#[tokio::test]
async fn a_mod_that_fails_does_not_hold_the_others_back() {
    let world = endorsed_for_long("b");
    {
        let mut remote = world.api.remote();
        remote.add_mod("a", 10);
        remote.endorse("a", 1, "2024-01-01T00:00:00Z");
        remote.endorse("a", 2, "2026-03-09T00:00:00Z");
    }
    world.track_and_sync().await;
    world.api.remote().endorser_errors.insert("a".to_owned());
    while world.service.backfill(BUDGET).await.unwrap().recorded > 0 {}
    assert_eq!(exact_days(&history(&world, "b").await), 90);
    let known = |history: Vec<DayPoint>| history[0].endorsements;
    assert_eq!(known(history(&world, "a").await), None);

    world.api.remote().endorser_errors.clear();
    world.service.backfill(BUDGET).await.unwrap();
    assert_eq!(known(history(&world, "a").await), Some(0));
}

#[tokio::test]
async fn the_past_is_not_news_but_a_new_endorsement_still_is() {
    let world = endorsed_for_long("a");
    world.track_and_sync().await;
    let before = world.feed(ActivityFilter::Endorsements).await;
    // Given after the synchronisation, so on the first page the backfill reads.
    world
        .api
        .remote()
        .endorse("a", 9_999, "2026-03-10T12:10:00Z");
    world.service.backfill(BUDGET).await.unwrap();
    assert_eq!(world.feed(ActivityFilter::Endorsements).await, before);

    let outcome = world.sync_at("2026-03-10T12:30:00Z").await;
    assert_eq!(outcome.report.new_endorsements, 1);
    assert_eq!(outcome.notices.len(), 1);
}

#[tokio::test]
async fn every_month_is_read_once() {
    let world = World::new(NOW);
    world.api.remote().add_mod("a", 1);
    world.api.remote().monthly = months(74);
    world.track_and_sync().await;
    assert_eq!(world.service.backfill(BUDGET).await.unwrap().recorded, 3);
    assert_eq!(world.service.backfill(BUDGET).await.unwrap().recorded, 0);
    assert_eq!(world.api.remote().monthly_requests, [1, 2, 3, 4]);

    let monthly = world.service.dashboard().await.unwrap().monthly;
    assert_eq!(monthly, months(74)[62..], "the dashboard keeps 12 months");
}

#[tokio::test]
async fn nothing_is_written_for_an_account_that_was_replaced() {
    let world = endorsed_for_long("a");
    world.track_and_sync().await;
    world.service.track_account(OTHER_AUTHOR).await.unwrap();
    assert_eq!(world.service.backfill(BUDGET).await.unwrap().recorded, 1);
    world.service.track_account(AUTHOR).await.unwrap();
    assert!(world.service.mods().await.unwrap().is_empty());
}

#[tokio::test]
async fn a_refused_cursor_restarts_from_the_latest_endorsement() {
    let world = endorsed_for_long("a");
    world.track_and_sync().await;
    world.service.backfill(BUDGET).await.unwrap();
    let known = exact_days(&history(&world, "a").await);
    world.api.remote().cursor_refusals = 1;
    let refused = world.service.backfill(BUDGET).await.unwrap();
    assert_eq!(refused.recorded, 0, "left alone until the next run");
    assert_eq!(exact_days(&history(&world, "a").await), known);

    world.api.remote().cursor_refusals = 0;
    world.api.remote().endorser_requests.clear();
    while world.service.backfill(BUDGET).await.unwrap().recorded > 0 {}
    assert_eq!(exact_days(&history(&world, "a").await), 90);
    let requests = world.api.remote().endorser_requests.len();
    assert_eq!(requests, (DAYS * PER_DAY).div_ceil(HISTORY_PAGE));
}

#[tokio::test]
async fn cursors_refused_for_ever_cost_little() {
    let world = endorsed_for_long("a");
    world.track_and_sync().await;
    world.api.remote().cursor_refusals = u32::MAX;
    world.api.remote().endorser_requests.clear();
    for _ in 0..64 {
        world.service.backfill(BUDGET).await.unwrap();
    }
    let requests = world.api.remote().endorser_requests.len();
    assert!(requests <= 64 + 8, "{requests} requests in 64 runs");

    // Not given up for all that.
    world.api.remote().cursor_refusals = 0;
    for _ in 0..70 {
        world.service.backfill(BUDGET).await.unwrap();
    }
    assert_eq!(exact_days(&history(&world, "a").await), 90);
}

#[tokio::test]
async fn months_are_read_again_after_an_empty_answer() {
    let world = World::new(NOW);
    world.api.remote().add_mod("a", 1);
    world.track_and_sync().await;
    assert_eq!(world.service.backfill(BUDGET).await.unwrap().recorded, 0);
    world.api.remote().monthly = months(45);
    world.sync_at("2026-03-10T13:00:00Z").await;
    assert_eq!(world.service.backfill(BUDGET).await.unwrap().recorded, 2);
    assert_eq!(world.service.backfill(BUDGET).await.unwrap().recorded, 0);
}
