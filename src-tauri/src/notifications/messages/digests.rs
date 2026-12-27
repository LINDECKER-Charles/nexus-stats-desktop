//! The daily digest of several profiles: one notification that lists those with something to say,
//! rather than one each at the same minute. Kudos and profile views are left out of that list, where
//! each profile has a single line.

use nexus_stats_core::ProfileDigest;

use super::{Message, digest, digest_title, gains, quiet_digest};
use crate::language::Language;

/// Notifications show about this many lines.
const MAX_LINES: usize = 4;

/// Names the profiles when several are `followed`. Days are not mixed: a profile that could not be
/// read until this morning is still at yesterday.
pub fn sum_up(language: Language, digests: &[ProfileDigest], followed: usize) -> Vec<Message> {
    if followed <= 1 {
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
        .filter_map(|digests| sum_up_day(language, digests, followed))
        .collect()
}

fn sum_up_day(language: Language, digests: &[&ProfileDigest], followed: usize) -> Option<Message> {
    let first = digests.first()?;
    let busy: Vec<_> = digests
        .iter()
        .filter(|digest| digest.summary.totals.active_mods > 0)
        .collect();
    Some(match busy.as_slice() {
        // Nothing happened to anyone: there is nobody to name.
        [] if digests.len() >= followed => quiet_digest(language, &first.summary),
        // The others have yet to be read, or were summed up before.
        [] => {
            let names = digests.iter().map(|digest| digest.profile_name.clone());
            let names = fold(language, names.collect()).join(", ");
            let message = match digests {
                [only] => digest(language, &only.summary),
                // What the account of one of them gained is not that of the others.
                _ => quiet_digest(language, &first.summary),
            };
            message.about(Some(&names))
        }
        [only] => digest(language, &only.summary).about(Some(&only.profile_name)),
        several => Message {
            title: digest_title(language, &first.summary),
            body: lines(language, several),
        },
    })
}

fn lines(language: Language, digests: &[&&ProfileDigest]) -> String {
    let separator = language.pick(":", " :");
    let line = |digest: &&&ProfileDigest| {
        let gains = gains(language, &digest.summary);
        format!("{}{separator} {gains}", digest.profile_name)
    };
    fold(language, digests.iter().map(line).collect()).join("\n")
}

/// Keeps what fits, and counts the rest.
fn fold(language: Language, mut items: Vec<String>) -> Vec<String> {
    if items.len() > MAX_LINES {
        let folded = items.split_off(MAX_LINES - 1).len();
        let others = language.pick("more profiles", "autres profils");
        items.push(format!("+ {folded} {others}"));
    }
    items
}

#[cfg(test)]
mod tests {
    use super::super::tests::{day, summary};
    use super::*;
    use nexus_stats_core::domain::{AccountGains, DailySummary};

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
            sum_up(Language::En, &digests, 1),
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
        let message = only(sum_up(Language::Fr, &digests, digests.len()));
        assert_eq!(message.title, "Vos mods aujourd'hui");
        assert_eq!(
            message.body,
            "Ada : +42 téléchargements, +1 endorsement\nLinus : +1 téléchargement, +0 endorsement"
        );
    }

    #[test]
    fn one_busy_profile_keeps_the_detail_and_is_named() {
        let digests = [of("Ada", summary(42, 1, 1)), of("Grace", summary(0, 0, 0))];
        let message = only(sum_up(Language::En, &digests, digests.len()));
        assert_eq!(message.title, "Ada · Your mods today");
        assert!(message.body.ends_with("Most active: Better Lanterns"));
    }

    #[test]
    fn a_quiet_day_for_everyone_is_said_once() {
        let digests = ["Ada", "Grace"].map(|name| of(name, summary(0, 0, 0)));
        let messages = sum_up(Language::En, &digests, digests.len());
        assert_eq!(messages, [digest(Language::En, &summary(0, 0, 0))]);
    }

    #[test]
    fn gains_of_an_account_are_only_told_next_to_its_name() {
        let viewed = |mods: DailySummary| DailySummary {
            account_gains: Some(AccountGains {
                kudos: 2,
                profile_views: 35,
                since: None,
            }),
            ..mods
        };
        let quiet = ["Ada", "Grace"].map(|name| of(name, viewed(summary(0, 0, 0))));
        for followed in [2, 3] {
            let message = only(sum_up(Language::En, &quiet, followed));
            assert_eq!(message.body, "No new download or endorsement.");
        }

        let alone = [of("Ada", viewed(summary(0, 0, 0)))];
        let message = only(sum_up(Language::En, &alone, 2));
        assert_eq!(message.title, "Ada · Your mods today");
        assert!(message.body.ends_with("\n+2 kudos, +35 profile views"));
    }

    #[test]
    fn folds_the_profiles_that_do_not_fit() {
        let digests: Vec<_> = (1..=10)
            .map(|index| of(&format!("Author {index}"), summary(5, 0, 1)))
            .collect();
        let message = only(sum_up(Language::En, &digests, digests.len()));
        assert_eq!(message.body.lines().count(), MAX_LINES);
        assert!(message.body.ends_with("+ 7 more profiles"));
    }

    #[test]
    fn does_not_mix_days() {
        let digests = [of("Ada", summary(42, 1, 1)), of("Grace", late(7))];
        let messages = sum_up(Language::En, &digests, digests.len());
        let titles: Vec<_> = messages.iter().map(|message| &message.title).collect();
        assert_eq!(
            titles,
            ["Grace · Your mods yesterday", "Ada · Your mods today"]
        );
    }

    #[test]
    fn a_quiet_profile_is_named_when_others_are_left_out() {
        let late = [of("Grace", summary(0, 0, 0))];
        let message = only(sum_up(Language::Fr, &late, 2));
        assert_eq!(message.title, "Grace · Vos mods aujourd'hui");

        let some = ["Ada", "Grace"].map(|name| of(name, summary(0, 0, 0)));
        let message = only(sum_up(Language::En, &some, 3));
        assert_eq!(message.title, "Ada, Grace · Your mods today");
    }
}
