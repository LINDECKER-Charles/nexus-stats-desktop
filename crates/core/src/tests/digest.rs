use super::support::{World, day};
use crate::domain::Settings;
use crate::error::CoreError;

fn digest_at(time: &str) -> Settings {
    Settings {
        daily_digest_time: time.to_owned(),
        ..Settings::default()
    }
}

#[tokio::test]
async fn is_handed_out_once_a_day_after_its_time() {
    let world = World::tracking("2026-03-10T09:00:00Z", 100).await;
    let mut handed_out = Vec::new();
    for (now, sync) in [
        ("2026-03-10T19:59:00Z", true),
        ("2026-03-10T20:00:00Z", true),
        ("2026-03-10T20:01:00Z", true),
        ("2026-03-11T20:30:00Z", false),
        ("2026-03-11T21:00:00Z", true),
    ] {
        if sync {
            world.api.remote().get("a").downloads += 1;
            world.sync_at(now).await;
        } else {
            world.clock.set(now);
        }
        let digest = world.service.take_due_digest().await.unwrap();
        handed_out.push(digest.map(|summary| summary.totals.downloads));
    }
    assert_eq!(handed_out, [None, Some(2), None, None, Some(1)]);
}

#[tokio::test]
async fn respects_the_settings() {
    let world = World::tracking("2026-03-10T21:00:00Z", 100).await;
    let service = &world.service;
    let disabled = Settings {
        daily_digest_enabled: false,
        ..Settings::default()
    };
    service.update_settings(disabled).await.unwrap();
    assert_eq!(service.take_due_digest().await.unwrap(), None);
    service.update_settings(digest_at("22:00")).await.unwrap();
    assert_eq!(service.take_due_digest().await.unwrap(), None);
    service.update_settings(digest_at("08:30")).await.unwrap();
    assert!(service.take_due_digest().await.unwrap().is_some());
}

#[tokio::test]
async fn invalid_settings_are_not_saved() {
    let world = World::new("2026-03-10T21:00:00Z");
    let result = world.service.update_settings(digest_at("25:00")).await;
    assert!(matches!(result, Err(CoreError::InvalidInput(_))));
    assert_eq!(world.service.settings().await.unwrap(), Settings::default());
}

#[tokio::test]
async fn yesterday_is_caught_up_when_the_computer_was_off_at_digest_time() {
    let world = World::tracking("2026-03-10T09:00:00Z", 100).await;
    let mut handed_out = Vec::new();
    for (now, downloads) in [
        ("2026-03-10T17:00:00Z", 104),
        ("2026-03-11T09:00:00Z", 109),
        ("2026-03-11T17:00:00Z", 110),
        ("2026-03-12T09:00:00Z", 111),
        // Off for the whole of the 13th: there is no yesterday to sum up.
        ("2026-03-14T09:00:00Z", 120),
        ("2026-03-14T20:00:00Z", 121),
        ("2026-03-15T09:00:00Z", 122),
    ] {
        world.api.remote().get("a").downloads = downloads;
        world.sync_at(now).await;
        let digest = world.service.take_due_digest().await.unwrap();
        handed_out.push(digest.map(|summary| (summary.day, summary.totals.downloads)));
        assert_eq!(world.service.take_due_digest().await.unwrap(), None);
    }
    assert_eq!(
        handed_out,
        [
            None,
            Some((day("2026-03-10"), 4)),
            None,
            Some((day("2026-03-11"), 6)),
            None,
            Some((day("2026-03-14"), 10)),
            None,
        ]
    );
}

#[tokio::test]
async fn a_clock_that_was_ahead_does_not_silence_the_next_days() {
    let world = World::tracking("2026-04-10T21:00:00Z", 100).await;
    assert!(world.service.take_due_digest().await.unwrap().is_some());
    world.sync_at("2026-03-11T21:00:00Z").await;
    assert!(world.service.take_due_digest().await.unwrap().is_some());
}
