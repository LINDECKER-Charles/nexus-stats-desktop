//! The daily digest of several profiles: one notification that lists those with something to say,
//! rather than one each at the same minute.

use nexus_stats_core::ProfileDigest;

use super::{Message, digest, digest_title, gains};
use crate::language::Language;

/// Notifications show about this many lines.
const MAX_LINES: usize = 4;

/// Names the profiles when `several` are followed. Days are not mixed: a profile that could not be
/// read until this morning is still at yesterday.
pub fn sum_up(language: Language, digests: &[ProfileDigest], several: bool) -> Vec<Message> {
    if !several {
        return digests
            .iter()
            .map(|only| digest(language, &only.summary))
            .collect();
    }
    let (today, before): (Vec<_>, Vec<_>) = digests
        .iter()
        .partition(|digest| digest.summary.day == digest.summary.last_day);
    [before, today]
        .iter()
        .filter_map(|digests| sum_up_day(language, digests))
        .collect()
}

fn sum_up_day(language: Language, digests: &[&ProfileDigest]) -> Option<Message> {
    let first = digests.first()?;
    let busy: Vec<_> = digests
        .iter()
        .filter(|digest| digest.summary.totals.active_mods > 0)
        .collect();
    Some(match busy.as_slice() {
        // Nothing happened to anyone: there is nobody to name.
        [] => digest(language, &first.summary),
        [only] => digest(language, &only.summary).about(Some(&only.profile_name)),
        several => Message {
            title: digest_title(language, &first.summary),
            body: lines(language, several),
        },
    })
}

fn lines(language: Language, digests: &[&&ProfileDigest]) -> String {
    let shown = if digests.len() > MAX_LINES {
        MAX_LINES - 1
    } else {
        digests.len()
    };
    let mut lines: Vec<_> = digests[..shown]
        .iter()
        .map(|digest| {
            let separator = language.pick(":", " :");
            let gains = gains(language, &digest.summary);
            format!("{}{separator} {gains}", digest.profile_name)
        })
        .collect();
    let folded = digests.len() - shown;
    if folded > 0 {
        let others = language.pick("more profiles", "autres profils");
        lines.push(format!("+ {folded} {others}"));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::super::tests::{day, summary};
    use super::*;
    use nexus_stats_core::domain::DailySummary;

    fn of(name: &str, summary: DailySummary) -> ProfileDigest {
        ProfileDigest {
            profile_name: name.to_owned(),
            summary,
        }
    }

    fn late(downloads: i64) -> DailySummary {
        DailySummary {
            last_day: day("2026-01-03"),
            ..summary(downloads, 0, 1)
        }
    }

    fn only(mut messages: Vec<Message>) -> Message {
        assert_eq!(messages.len(), 1);
        messages.remove(0)
    }

    #[test]
    fn a_single_profile_is_not_named() {
        let only = summary(42, 1, 1);
        let digests = [of("Ada", only.clone())];
        assert_eq!(
            sum_up(Language::En, &digests, false),
            [digest(Language::En, &only)]
        );
    }

    #[test]
    fn lists_the_profiles_that_have_something_to_say() {
        let digests = [
            of("Ada", summary(42, 1, 1)),
            of("Grace", summary(0, 0, 0)),
            of("Linus", summary(1, 0, 1)),
        ];
        let message = only(sum_up(Language::Fr, &digests, true));
        assert_eq!(message.title, "Vos mods aujourd'hui");
        assert_eq!(
            message.body,
            "Ada : +42 téléchargements, +1 endorsement\nLinus : +1 téléchargement, +0 endorsement"
        );
    }

    #[test]
    fn one_busy_profile_keeps_the_detail_and_is_named() {
        let digests = [of("Ada", summary(42, 1, 1)), of("Grace", summary(0, 0, 0))];
        let message = only(sum_up(Language::En, &digests, true));
        assert_eq!(message.title, "Ada · Your mods today");
        assert!(message.body.ends_with("Most active: Better Lanterns"));
    }

    #[test]
    fn a_quiet_day_for_everyone_is_said_once() {
        let digests = ["Ada", "Grace"].map(|name| of(name, summary(0, 0, 0)));
        let messages = sum_up(Language::En, &digests, true);
        assert_eq!(messages, [digest(Language::En, &summary(0, 0, 0))]);
    }

    #[test]
    fn folds_the_profiles_that_do_not_fit() {
        let digests: Vec<_> = (1..=10)
            .map(|index| of(&format!("Author {index}"), summary(5, 0, 1)))
            .collect();
        let message = only(sum_up(Language::En, &digests, true));
        assert_eq!(message.body.lines().count(), MAX_LINES);
        assert!(message.body.ends_with("+ 7 more profiles"));
    }

    #[test]
    fn does_not_mix_days() {
        let digests = [of("Ada", summary(42, 1, 1)), of("Grace", late(7))];
        let messages = sum_up(Language::En, &digests, true);
        let titles: Vec<_> = messages.iter().map(|message| &message.title).collect();
        assert_eq!(
            titles,
            ["Grace · Your mods yesterday", "Ada · Your mods today"]
        );
    }
}
