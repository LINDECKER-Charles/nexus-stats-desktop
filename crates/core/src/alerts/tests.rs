use super::*;

const TODAY: &str = "2026-03-10";

fn day(text: &str) -> Date {
    text.parse().unwrap()
}

fn change(before: u64, after: u64) -> CounterChange {
    CounterChange {
        before,
        after,
        gained_today: 0,
        baseline_day: Some(day("2026-03-09")),
    }
}

fn gain(gained_today: i64, baseline: Option<&str>) -> CounterChange {
    CounterChange {
        before: 1,
        after: 1,
        gained_today,
        baseline_day: baseline.map(day),
    }
}

fn observe(downloads: CounterChange) -> Observation {
    Observation {
        mod_uid: "a".to_owned(),
        downloads,
        endorsements: change(0, 0),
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

fn fire(rule: &Rule, observation: &Observation, fired: &[FiringKey]) -> Vec<Firing> {
    let mut log = FiredLog::default();
    for key in fired {
        log.insert(rule.id, observation.mod_uid.clone(), *key);
    }
    evaluate(
        std::slice::from_ref(rule),
        std::slice::from_ref(observation),
        &log,
        day(TODAY),
    )
}

const DOWNLOADS_MILESTONE: AlertTrigger = AlertTrigger::Milestone {
    metric: Metric::Downloads,
};

#[test]
fn milestones_fire_when_crossed() {
    #[allow(clippy::type_complexity)]
    let cases: [(&str, u64, u64, &[FiringKey], Option<u64>); 9] = [
        ("below the first step", 0, 9, &[], None),
        ("exactly on a step", 9, 10, &[], Some(10)),
        ("already past it", 10, 24, &[], None),
        ("several at once", 8, 260, &[], Some(250)),
        ("unchanged", 100, 100, &[], None),
        ("falling", 120, 90, &[], None),
        ("crossed again", 90, 120, &[FiringKey::Step(100)], None),
        ("under a higher one", 90, 120, &[FiringKey::Step(250)], None),
        (
            "above a former one",
            90,
            120,
            &[FiringKey::Step(50)],
            Some(100),
        ),
    ];
    for (name, before, after, fired, expected) in cases {
        let firings = fire(
            &rule(DOWNLOADS_MILESTONE),
            &observe(change(before, after)),
            fired,
        );
        let step = firings.first().map(|firing| firing.value);
        assert_eq!(step, expected, "{name}");
        assert_eq!(
            firings.first().map(|firing| firing.key),
            expected.map(FiringKey::Step),
            "{name}"
        );
    }
}

#[test]
fn totals_fire_once_when_crossed() {
    #[allow(clippy::type_complexity)]
    let cases: [(&str, u64, u64, &[FiringKey], bool); 6] = [
        ("not yet", 10, 99, &[], false),
        ("reached", 99, 100, &[], true),
        ("jumped over", 50, 400, &[], true),
        ("already above", 100, 101, &[], false),
        ("falling through", 101, 99, &[], false),
        ("crossed again", 99, 101, &[FiringKey::Total], false),
    ];
    let trigger = AlertTrigger::TotalReached {
        metric: Metric::Downloads,
        value: 100,
    };
    for (name, before, after, fired, expected) in cases {
        let firings = fire(
            &rule(trigger.clone()),
            &observe(change(before, after)),
            fired,
        );
        assert_eq!(!firings.is_empty(), expected, "{name}");
        assert!(firings.iter().all(|firing| firing.value == 100), "{name}");
    }
}

type DailyCase<'a> = (
    &'a str,
    i64,
    Option<&'a str>,
    Option<FiringKey>,
    Option<(u64, Option<&'a str>)>,
);

#[test]
fn daily_gains_fire_once_a_day() {
    let yesterday = Some("2026-03-09");
    let cases: [DailyCase<'_>; 8] = [
        ("below", 4, yesterday, None, None),
        ("at the threshold", 5, yesterday, None, Some((5, None))),
        ("above", 12, yesterday, None, Some((12, None))),
        ("negative", -30, yesterday, None, None),
        ("first observation", 6, None, None, Some((6, None))),
        (
            "after a gap",
            7,
            Some("2026-03-05"),
            None,
            Some((7, Some("2026-03-05"))),
        ),
        (
            "already announced",
            9,
            yesterday,
            Some(FiringKey::Day(day(TODAY))),
            None,
        ),
        (
            "announced yesterday",
            9,
            yesterday,
            Some(FiringKey::Day(day("2026-03-09"))),
            Some((9, None)),
        ),
    ];
    let trigger = AlertTrigger::DailyGain {
        metric: Metric::Downloads,
        threshold: 5,
    };
    for (name, gained, baseline, fired, expected) in cases {
        let fired: Vec<_> = fired.into_iter().collect();
        let firings = fire(
            &rule(trigger.clone()),
            &observe(gain(gained, baseline)),
            &fired,
        );
        let got = firings.first().map(|firing| (firing.value, firing.since));
        assert_eq!(got, expected.map(|(v, d)| (v, d.map(day))), "{name}");
    }
}

#[test]
fn only_enabled_rules_watching_the_mod_fire() {
    let observation = observe(change(9, 10));
    let cases = [
        (None, true, true),
        (Some("a"), true, true),
        (Some("b"), true, false),
        (None, false, false),
    ];
    for (case, (watched, enabled, expected)) in cases.into_iter().enumerate() {
        let rule = Rule {
            mod_uid: watched.map(str::to_owned),
            enabled,
            ..rule(DOWNLOADS_MILESTONE)
        };
        let fired = !fire(&rule, &observation, &[]).is_empty();
        assert_eq!(fired, expected, "case {case}");

        let endorsement = Rule {
            trigger: AlertTrigger::NewEndorsement,
            ..rule
        };
        assert!(fire(&endorsement, &observation, &[]).is_empty());
        assert_eq!(announces_endorsements(&[endorsement], "a"), expected);
    }
}

#[test]
fn metrics_are_watched_separately() {
    let observation = Observation {
        mod_uid: "a".to_owned(),
        downloads: change(500, 501),
        endorsements: change(24, 25),
    };
    let endorsements = rule(AlertTrigger::Milestone {
        metric: Metric::Endorsements,
    });
    assert_eq!(fire(&endorsements, &observation, &[])[0].value, 25);
    assert!(fire(&rule(DOWNLOADS_MILESTONE), &observation, &[]).is_empty());
}

#[test]
fn firing_keys_round_trip() {
    for key in [
        FiringKey::Day(day(TODAY)),
        FiringKey::Total,
        FiringKey::Step(2_500),
    ] {
        assert_eq!(FiringKey::parse(&key.encode()), Some(key));
    }
    assert_eq!(FiringKey::parse("step:x"), None);
    assert_eq!(FiringKey::parse("other"), None);
}
