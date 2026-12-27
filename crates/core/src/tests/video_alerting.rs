//! Alerts about the videos, from a reading to the activity feed.

use super::support::day;
use super::video_support::{FIRST, Studio, counts};
use crate::domain::{
    ActivityFilter, ActivityKind, ActivitySubject, AlertRuleDraft, AlertTrigger, VideoCounter,
    VideoCounts,
};
use crate::sync::Notice;
use crate::videos::ReadingOutcome;

const LIKES: VideoCounter = VideoCounter::Likes;
const LATER: &str = "2026-03-10T12:30:00Z";
const NEXT_DAY: &str = "2026-03-11T12:00:00Z";

fn draft(mod_uid: Option<&str>, trigger: AlertTrigger) -> AlertRuleDraft {
    AlertRuleDraft {
        mod_uid: mod_uid.map(str::to_owned),
        trigger,
        enabled: true,
    }
}

/// Values announced, next to the former ones.
fn alerts(outcome: &ReadingOutcome) -> Vec<(u64, u64)> {
    let values = outcome.notices.iter().map(|notice| match notice {
        Notice::Alert(item) => match &item.kind {
            ActivityKind::VideoAlertTriggered {
                value, previous, ..
            } => (*value, previous.value),
            kind => panic!("{kind:?}"),
        },
        Notice::Endorsements { .. } => panic!("{notice:?}"),
    });
    values.collect()
}

/// Follows `v1`, linked to mod `a`, with one rule only.
async fn watching(trigger: AlertTrigger, mod_uid: Option<&str>) -> (Studio, i64) {
    let studio = Studio::new().await;
    let service = &studio.world.service;
    for rule in service.alert_rules().await.unwrap() {
        service.delete_alert_rule(rule.id).await.unwrap();
    }
    let saved = service.save_alert_rule(None, draft(mod_uid, trigger));
    let id = saved.await.unwrap().id;
    studio.follow("v1", &["a"]).await;
    (studio, id)
}

#[tokio::test]
async fn likes_and_comments_are_announced_by_default() {
    let studio = Studio::new().await;
    studio.follow("v1", &["a"]).await;
    let first = studio.see(FIRST, "v1", counts(1_000, 10, 1)).await;
    assert!(first.notices.is_empty(), "the first reading is silent");

    let outcome = studio.see(NEXT_DAY, "v1", counts(9_000, 12, 3)).await;
    assert_eq!(alerts(&outcome), [(12, 10), (3, 1)]);
    let same = studio.see("2026-03-11T12:30:00Z", "v1", counts(9_500, 12, 3));
    assert!(same.await.notices.is_empty());

    // The notices carry the very items of the feed.
    let feed = studio.world.feed(ActivityFilter::Videos).await;
    let told: Vec<_> = feed.iter().rev().cloned().map(Notice::Alert).collect();
    assert_eq!(outcome.notices, told);
    let video = studio.video("v1").await.reference;
    assert_eq!(feed[0].subject, ActivitySubject::Video(video));
    assert!(!feed[0].read);
    let ActivityKind::VideoAlertTriggered { previous, .. } = &feed[0].kind else {
        panic!("{:?}", feed[0]);
    };
    assert_eq!(previous.day, day("2026-03-10"));
    assert!(studio.world.feed(ActivityFilter::Alerts).await.is_empty());
}

#[tokio::test]
async fn activity_compares_with_the_previous_reading_even_of_the_same_day() {
    let (studio, _) = watching(AlertTrigger::VideoActivity { counter: LIKES }, None).await;
    let hidden = VideoCounts {
        likes: None,
        ..counts(1_000, 0, 1)
    };
    let mut fired = Vec::new();
    for likes in [
        counts(1_000, 10, 1),
        counts(1_000, 12, 1),
        counts(1_000, 11, 1),
    ] {
        fired.push(alerts(&studio.see(LATER, "v1", likes).await));
    }
    for likes in [counts(1_000, 13, 1), hidden, counts(1_000, 14, 1)] {
        fired.push(alerts(&studio.see(LATER, "v1", likes).await));
    }
    let nothing = Vec::new;
    assert_eq!(
        fired,
        [
            nothing(),
            vec![(12, 10)],
            nothing(),
            vec![(13, 11)],
            nothing(),
            nothing()
        ]
    );
}

#[tokio::test]
async fn a_rule_about_a_mod_watches_the_videos_linked_to_it() {
    let trigger = AlertTrigger::VideoActivity { counter: LIKES };
    let (studio, _) = watching(trigger, Some("a")).await;
    studio.follow("v2", &["b"]).await;
    studio.read_at(FIRST).await;
    studio.youtube().get("v2").counts = counts(2_000, 30, 2);
    let outcome = studio.see(LATER, "v1", counts(1_000, 11, 1)).await;
    assert_eq!(alerts(&outcome), [(11, 10)]);

    studio.follow("v2", &["b", "a"]).await;
    studio.youtube().get("v2").counts = counts(2_000, 31, 2);
    assert_eq!(alerts(&studio.read_at(LATER).await), [(31, 30)]);
}

#[tokio::test]
async fn a_counter_that_climbs_back_repeats_no_milestone_nor_total() {
    for trigger in [
        AlertTrigger::VideoMilestone { counter: LIKES },
        AlertTrigger::VideoTotalReached {
            counter: LIKES,
            value: 100,
        },
    ] {
        let (studio, id) = watching(trigger.clone(), None).await;
        let mut fired = Vec::new();
        for likes in [90, 105, 95, 110] {
            fired.push(alerts(&studio.see(LATER, "v1", counts(1, likes, 1)).await));
        }
        assert_eq!(
            fired,
            [vec![], vec![(105, 90)], vec![], vec![]],
            "{trigger:?}"
        );

        // Watching something else, it starts afresh.
        let changed = draft(Some("a"), trigger);
        let service = &studio.world.service;
        service.save_alert_rule(Some(id), changed).await.unwrap();
        studio.see(LATER, "v1", counts(1, 95, 1)).await;
        let again = studio.see(LATER, "v1", counts(1, 110, 1)).await;
        assert_eq!(alerts(&again), [(110, 95)]);
    }
}

#[tokio::test]
async fn a_total_crossed_while_the_counter_was_hidden_is_announced_once() {
    let total = AlertTrigger::VideoTotalReached {
        counter: LIKES,
        value: 100,
    };
    let (studio, _) = watching(total, None).await;
    let hidden = VideoCounts {
        likes: None,
        ..counts(1, 0, 1)
    };
    let mut fired = Vec::new();
    for (now, seen) in [
        (FIRST, counts(1, 90, 1)),
        (NEXT_DAY, hidden),
        ("2026-03-12T12:00:00Z", hidden),
        ("2026-03-13T12:00:00Z", counts(1, 110, 1)),
        ("2026-03-14T12:00:00Z", hidden),
        ("2026-03-15T12:00:00Z", counts(1, 120, 1)),
    ] {
        fired.extend(alerts(&studio.see(now, "v1", seen).await));
    }
    assert_eq!(fired, [(110, 90)]);
}

#[tokio::test]
async fn a_day_that_comes_back_repeats_nothing() {
    let (studio, _) = watching(AlertTrigger::VideoActivity { counter: LIKES }, None).await;
    let mut fired = Vec::new();
    for (now, likes) in [
        ("2026-03-10T23:00:00Z", 10),
        ("2026-03-11T00:30:00Z", 12),
        ("2026-03-10T23:30:00Z", 12),
        ("2026-03-10T23:40:00Z", 13),
        ("2026-03-10T23:50:00Z", 13),
    ] {
        fired.push(alerts(&studio.see(now, "v1", counts(1, likes, 1)).await));
    }
    assert_eq!(
        fired,
        [vec![], vec![(12, 10)], vec![], vec![(13, 12)], vec![]]
    );
}

#[tokio::test]
async fn synchronising_the_mods_never_fires_a_rule_about_videos() {
    let studio = Studio::new().await;
    studio.follow("v1", &["a"]).await;
    studio.read_at(FIRST).await;
    studio.youtube().get("v1").counts = counts(9_000, 99, 9);
    let outcome = studio.world.sync_at(NEXT_DAY).await;
    assert!(outcome.notices.is_empty());
    assert_eq!(studio.youtube().readings.len(), 2, "nor asks a platform");
}
