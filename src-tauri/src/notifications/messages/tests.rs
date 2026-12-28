use jiff::Timestamp;
use nexus_stats_core::domain::{AccountGains, DayTotals, ModRef};

use super::*;

fn reference() -> ModRef {
    ModRef {
        uid: "1".to_owned(),
        name: "Better Lanterns".to_owned(),
        game_name: "Some Game".to_owned(),
        url: "https://www.nexusmods.com/somegame/mods/1".to_owned(),
        thumbnail_url: None,
        adult_content: false,
    }
}

pub fn endorsements(members: &[&str], total: u32) -> Notice {
    Notice::Endorsements {
        reference: reference(),
        member_names: members.iter().map(ToString::to_string).collect(),
        total,
    }
}

fn alert(trigger: AlertTrigger, value: u64, since: Option<Date>) -> Notice {
    Notice::Alert(ActivityItem {
        id: 1,
        occurred_at: Timestamp::UNIX_EPOCH,
        read: false,
        subject: ActivitySubject::Mod(reference()),
        kind: ActivityKind::AlertTriggered {
            trigger,
            value,
            since,
        },
    })
}

pub fn day(value: &str) -> Date {
    value.parse().unwrap_or_default()
}

pub fn summary(downloads: i64, endorsements: u32, active_mods: u32) -> DailySummary {
    DailySummary {
        day: day("2026-01-02"),
        observed: true,
        downloads_since: None,
        totals: DayTotals {
            downloads,
            endorsements,
            active_mods,
        },
        previous_totals: None,
        account_gains: None,
        previous_account_gains: None,
        posts: None,
        platforms: Vec::new(),
        videos: Vec::new(),
        mods: vec![ModDayStats {
            reference: reference(),
            downloads_gained: downloads,
            endorsements_gained: endorsements,
            downloads_total: 2_000,
            endorsements_total: 12,
        }],
        first_day: day("2026-01-01"),
        last_day: day("2026-01-02"),
    }
}

#[test]
fn names_the_members_who_endorsed() {
    for (members, en, fr) in [
        (
            vec!["Ada"],
            "Ada endorsed your mod (12 endorsements)",
            "Ada a endorsé votre mod (12 endorsements)",
        ),
        (
            vec!["Ada", "Linus"],
            "Ada and Linus endorsed your mod (12 endorsements)",
            "Ada et Linus ont endorsé votre mod (12 endorsements)",
        ),
        (
            vec!["Ada", "Linus", "Grace"],
            "Ada and 2 others endorsed your mod (12 endorsements)",
            "Ada et 2 autres ont endorsé votre mod (12 endorsements)",
        ),
    ] {
        let value = endorsements(&members, 12);
        assert_eq!(notice(Language::En, &value).title, "Better Lanterns");
        assert_eq!(notice(Language::En, &value).body, en);
        assert_eq!(notice(Language::Fr, &value).body, fr);
    }
}

#[test]
fn says_what_a_rule_saw() {
    let gain = AlertTrigger::DailyGain {
        metric: Metric::Downloads,
        threshold: 50,
    };
    let step = AlertTrigger::Milestone {
        metric: Metric::Downloads,
    };
    for (value, en, fr) in [
        (
            alert(gain.clone(), 63, None),
            "+63 downloads today",
            "+63 téléchargements aujourd'hui",
        ),
        (
            alert(gain, 63, Some(day("2026-01-02"))),
            "+63 downloads since 2026-01-02",
            "+63 téléchargements depuis le 02/01/2026",
        ),
        (
            alert(step, 1_000, None),
            "Just reached 1,000 downloads",
            "Vient d'atteindre 1\u{202f}000 téléchargements",
        ),
    ] {
        assert_eq!(notice(Language::En, &value).body, en);
        assert_eq!(notice(Language::Fr, &value).body, fr);
    }
}

#[test]
fn sums_up_the_day() {
    assert_eq!(
        digest(Language::Fr, &summary(42, 1, 1)).body,
        "+42 téléchargements, +1 endorsement\nLe plus actif : Better Lanterns"
    );
    assert_eq!(
        digest(Language::En, &summary(0, 0, 0)).body,
        "No new download or endorsement."
    );
}

#[test]
fn sums_up_what_the_account_gained() {
    let with = |mods: DailySummary, kudos, profile_views, since| DailySummary {
        account_gains: Some(AccountGains {
            kudos,
            profile_views,
            since,
        }),
        ..mods
    };
    let busy = with(summary(42, 1, 1), 1, 1_250, None);
    assert_eq!(
        digest(Language::Fr, &busy).body,
        "+42 téléchargements, +1 endorsement\n+1 kudos, +1\u{202f}250 vues du profil\n\
         Le plus actif : Better Lanterns"
    );
    // A kudos withdrawn is not worth a line.
    let quiet = with(summary(0, 0, 0), -1, 1, Some(day("2025-12-20")));
    assert_eq!(
        digest(Language::En, &quiet).body,
        "No new download or endorsement.\n+1 profile view since 2025-12-20"
    );
    let still = with(summary(0, 0, 0), 0, 0, None);
    assert_eq!(
        digest(Language::En, &still).body,
        "No new download or endorsement."
    );
}

#[test]
fn a_late_digest_says_which_period_it_covers() {
    let late = DailySummary {
        last_day: day("2026-01-03"),
        downloads_since: Some(day("2025-12-20")),
        ..summary(4_000, 2, 1)
    };
    let message = digest(Language::En, &late);
    assert_eq!(message.title, "Your mods yesterday");
    assert!(
        message
            .body
            .starts_with("+4,000 downloads since 2025-12-20, +2 endorsements")
    );
    assert_eq!(digest(Language::Fr, &late).title, "Vos mods hier");
}

#[test]
fn never_announces_a_negative_gain() {
    assert!(
        digest(Language::En, &summary(-3, 1, 1))
            .body
            .starts_with("+0 downloads, +1 endorsement")
    );
}
