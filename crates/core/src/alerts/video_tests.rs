use super::videos::*;
use super::*;
use crate::domain::{PreviousReading, VideoCounter, VideoCounts};

const LIKES: VideoCounter = VideoCounter::Likes;

fn reading(value: u64) -> PreviousReading {
    PreviousReading {
        value,
        day: "2026-03-09".parse().unwrap(),
    }
}

fn likes(before: Option<u64>, after: Option<u64>) -> VideoObservation {
    let before = PreviousCounts {
        likes: before.map(reading),
        ..PreviousCounts::default()
    };
    VideoObservation {
        video_id: 7,
        mod_uids: vec!["a".to_owned()],
        before,
        known: before,
        after: VideoCounts {
            likes: after,
            ..VideoCounts::default()
        },
    }
}

fn rule(trigger: AlertTrigger) -> Rule {
    Rule {
        id: 1,
        mod_uid: None,
        trigger,
        enabled: true,
    }
}

/// Value and key of the firing, once `fired` was announced.
fn fire(
    rule: &Rule,
    observation: &VideoObservation,
    fired: &[FiringKey],
) -> Option<(u64, Option<FiringKey>)> {
    let mut log = FiredLog::default();
    for key in fired {
        log.insert(rule.id, observation.video_id, *key);
    }
    let firings = evaluate_videos(
        std::slice::from_ref(rule),
        std::slice::from_ref(observation),
        &log,
    );
    assert!(firings.len() <= 1);
    firings.first().map(|firing| {
        assert_eq!(Some(firing.previous), observation.before.likes);
        (firing.value, firing.key)
    })
}

#[test]
fn activity_fires_each_time_the_counter_goes_up() {
    let rule = rule(AlertTrigger::VideoActivity { counter: LIKES });
    let cases = [
        ("up", Some(10), Some(12), Some((12, None))),
        ("still", Some(10), Some(10), None),
        ("down", Some(10), Some(9), None),
        ("unknown before", None, Some(12), None),
        ("unknown now", Some(10), None, None),
    ];
    for (name, before, after, expected) in cases {
        assert_eq!(fire(&rule, &likes(before, after), &[]), expected, "{name}");
    }
}

#[test]
fn a_total_fires_once_and_gives_the_counter() {
    let rule = rule(AlertTrigger::VideoTotalReached {
        counter: LIKES,
        value: 100,
    });
    let total = Some(FiringKey::Total);
    let cases = [
        ("not yet", 90, 99, vec![], None),
        ("jumped over", 90, 130, vec![], Some((130, total))),
        ("already above", 100, 130, vec![], None),
        (
            "dropped and climbed back",
            95,
            130,
            vec![FiringKey::Total],
            None,
        ),
    ];
    for (name, before, after, fired, expected) in cases {
        let observation = likes(Some(before), Some(after));
        assert_eq!(fire(&rule, &observation, &fired), expected, "{name}");
    }
}

#[test]
fn a_milestone_fires_once_per_step() {
    let rule = rule(AlertTrigger::VideoMilestone { counter: LIKES });
    let step = |step| Some(FiringKey::Step(step));
    let cases = [
        ("crossed", 90, 120, vec![], Some((120, step(100)))),
        ("several at once", 8, 260, vec![], Some((260, step(250)))),
        ("between two steps", 110, 120, vec![], None),
        ("crossed again", 90, 120, vec![FiringKey::Step(100)], None),
        (
            "under a higher one",
            90,
            120,
            vec![FiringKey::Step(250)],
            None,
        ),
        (
            "above a former one",
            90,
            120,
            vec![FiringKey::Step(50)],
            Some((120, step(100))),
        ),
    ];
    for (name, before, after, fired, expected) in cases {
        let observation = likes(Some(before), Some(after));
        assert_eq!(fire(&rule, &observation, &fired), expected, "{name}");
    }
}

#[test]
fn a_rule_watches_the_videos_of_its_mod_and_its_own_counter() {
    let observation = likes(Some(1), Some(2));
    let cases = [
        (None, true, LIKES, true),
        (Some("a"), true, LIKES, true),
        (Some("b"), true, LIKES, false),
        (None, false, LIKES, false),
        (None, true, VideoCounter::Comments, false),
    ];
    for (case, (mod_uid, enabled, counter, expected)) in cases.into_iter().enumerate() {
        let rule = Rule {
            mod_uid: mod_uid.map(str::to_owned),
            enabled,
            ..rule(AlertTrigger::VideoActivity { counter })
        };
        let fired = fire(&rule, &observation, &[]).is_some();
        assert_eq!(fired, expected, "case {case}");
    }
}

#[test]
fn rules_about_mods_ignore_videos() {
    let metric = Metric::Endorsements;
    for trigger in [
        AlertTrigger::NewEndorsement,
        AlertTrigger::Milestone { metric },
        AlertTrigger::DailyGain {
            metric,
            threshold: 1,
        },
        AlertTrigger::TotalReached { metric, value: 2 },
    ] {
        assert_eq!(fire(&rule(trigger), &likes(Some(1), Some(10)), &[]), None);
    }
}
