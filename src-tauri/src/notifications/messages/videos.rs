//! Alerts about the videos. They give the counter and its former value, as the platform gave them:
//! never the difference.

use nexus_stats_core::domain::{AlertTrigger, VideoCounter};

use crate::language::Language;

pub fn alert_body(language: Language, trigger: &AlertTrigger, value: u64, former: u64) -> String {
    let (reason, counter) = match trigger {
        AlertTrigger::VideoTotalReached { counter, .. } => (
            language.pick("Target reached: ", "Objectif atteint : "),
            *counter,
        ),
        AlertTrigger::VideoMilestone { counter } => (
            language.pick("Milestone passed: ", "Palier franchi : "),
            *counter,
        ),
        AlertTrigger::VideoActivity { counter } => ("", *counter),
        // Rules about mods never fire for a video.
        AlertTrigger::NewEndorsement
        | AlertTrigger::DailyGain { .. }
        | AlertTrigger::TotalReached { .. }
        | AlertTrigger::Milestone { .. } => return language.number(value),
    };
    let (now, former) = (counted(language, counter, value), language.number(former));
    match language {
        Language::En => format!("{reason}{now}, up from {former}"),
        Language::Fr => format!("{reason}{now}, contre {former} auparavant"),
    }
}

pub fn counted(language: Language, counter: VideoCounter, count: u64) -> String {
    let plural = language.is_plural(count);
    let noun = match (counter, plural) {
        (VideoCounter::Views, false) => language.pick("view", "vue"),
        (VideoCounter::Views, true) => language.pick("views", "vues"),
        (VideoCounter::Likes, false) => language.pick("like", "« J'aime »"),
        (VideoCounter::Likes, true) => language.pick("likes", "« J'aime »"),
        (VideoCounter::Comments, false) => language.pick("comment", "commentaire"),
        (VideoCounter::Comments, true) => language.pick("comments", "commentaires"),
    };
    format!("{} {noun}", language.number(count))
}

#[cfg(test)]
mod tests {
    use jiff::Timestamp;
    use nexus_stats_core::Notice;
    use nexus_stats_core::domain::{
        ActivityItem, ActivityKind, ActivitySubject, Platform, PreviousReading, VideoRef,
    };

    use super::super::{notice, tests::day};
    use super::*;

    fn alert(trigger: AlertTrigger, value: u64, former: u64) -> Notice {
        Notice::Alert(ActivityItem {
            id: 1,
            occurred_at: Timestamp::UNIX_EPOCH,
            read: false,
            subject: ActivitySubject::Video(VideoRef {
                id: 1,
                platform: Platform::Youtube,
                url: "https://www.youtube.com/watch?v=v1".to_owned(),
                title: "Lanterns, a tour".to_owned(),
                thumbnail_url: None,
            }),
            kind: ActivityKind::VideoAlertTriggered {
                trigger,
                value,
                previous: PreviousReading {
                    value: former,
                    day: day("2026-01-01"),
                },
            },
        })
    }

    #[test]
    fn gives_the_counter_and_its_former_value() {
        let (likes, comments) = (VideoCounter::Likes, VideoCounter::Comments);
        let total = AlertTrigger::VideoTotalReached {
            counter: VideoCounter::Views,
            value: 1_000,
        };
        for (trigger, value, former, en, fr) in [
            (
                AlertTrigger::VideoActivity { counter: likes },
                12,
                10,
                "12 likes, up from 10",
                "12 « J'aime », contre 10 auparavant",
            ),
            (
                AlertTrigger::VideoActivity { counter: comments },
                1,
                0,
                "1 comment, up from 0",
                "1 commentaire, contre 0 auparavant",
            ),
            (
                total,
                1_204,
                998,
                "Target reached: 1,204 views, up from 998",
                "Objectif atteint : 1\u{202f}204 vues, contre 998 auparavant",
            ),
            (
                AlertTrigger::VideoMilestone { counter: comments },
                52,
                49,
                "Milestone passed: 52 comments, up from 49",
                "Palier franchi : 52 commentaires, contre 49 auparavant",
            ),
        ] {
            let value = alert(trigger, value, former);
            assert_eq!(notice(Language::En, &value).title, "Lanterns, a tour");
            assert_eq!(notice(Language::En, &value).body, en);
            assert_eq!(notice(Language::Fr, &value).body, fr);
        }
    }

    #[test]
    fn counts_in_the_singular_and_in_the_plural() {
        use VideoCounter::{Comments, Likes, Views};
        for (counter, count, en, fr) in [
            (Views, 1, "1 view", "1 vue"),
            (Views, 0, "0 views", "0 vue"),
            (Views, 2, "2 views", "2 vues"),
            (Likes, 1, "1 like", "1 « J'aime »"),
            (Likes, 2, "2 likes", "2 « J'aime »"),
            (Comments, 0, "0 comments", "0 commentaire"),
            (Comments, 2, "2 comments", "2 commentaires"),
        ] {
            assert_eq!(counted(Language::En, counter, count), en);
            assert_eq!(counted(Language::Fr, counter, count), fr);
        }
    }
}
