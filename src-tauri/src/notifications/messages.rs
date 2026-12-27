use jiff::civil::Date;
use nexus_stats_core::Notice;
use nexus_stats_core::domain::{
    ActivityItem, ActivityKind, ActivitySubject, AlertTrigger, DailySummary, Metric, ModDayStats,
};

use crate::language::Language;

pub mod digests;
mod videos;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub title: String,
    pub body: String,
}

impl Message {
    /// Names the profile first: titles are cut at the end.
    pub fn about(self, profile: Option<&str>) -> Self {
        match profile {
            Some(profile) => Self {
                title: format!("{profile} · {}", self.title),
                body: self.body,
            },
            None => self,
        }
    }
}

pub fn notice(language: Language, notice: &Notice) -> Message {
    match notice {
        Notice::Endorsements {
            reference,
            member_names,
            total,
        } => endorsements(language, &reference.name, member_names, *total),
        Notice::Alert(item) => alert(language, item),
    }
}

pub fn overflow(language: Language, count: usize) -> Message {
    let count = count as u64;
    let noun = if language.is_plural(count) {
        language.pick("more updates", "autres nouveautés")
    } else {
        language.pick("more update", "autre nouveauté")
    };
    Message {
        title: format!("{} {noun}", language.number(count)),
        body: language
            .pick(
                "Open the app to see all the activity.",
                "Ouvrez l'application pour voir toute l'activité.",
            )
            .to_owned(),
    }
}

pub fn test(language: Language) -> Message {
    Message {
        title: "Nexus Stats Desktop".to_owned(),
        body: language
            .pick(
                "Notifications work. Your mods can reach you.",
                "Les notifications fonctionnent. Vos mods peuvent vous joindre.",
            )
            .to_owned(),
    }
}

/// Sums up today, or yesterday when the computer was off at the time of the digest.
pub fn digest(language: Language, summary: &DailySummary) -> Message {
    let is_quiet = summary.totals.active_mods == 0;
    let mut message = if is_quiet {
        quiet_digest(language, summary)
    } else {
        Message {
            title: digest_title(language, summary),
            body: gains(language, summary),
        }
    };
    let of_account = account_gains(language, summary);
    let top = summary.mods.first().filter(|_| !is_quiet);
    let top = top.map(|top| top_mod(language, top));
    for line in of_account.into_iter().chain(top) {
        message.body.push('\n');
        message.body.push_str(&line);
    }
    message
}

fn quiet_digest(language: Language, summary: &DailySummary) -> Message {
    Message {
        title: digest_title(language, summary),
        body: language
            .pick(
                "No new download or endorsement.",
                "Aucun nouveau téléchargement ni endorsement.",
            )
            .to_owned(),
    }
}

fn digest_title(language: Language, summary: &DailySummary) -> String {
    if summary.day == summary.last_day {
        language.pick("Your mods today", "Vos mods aujourd'hui")
    } else {
        language.pick("Your mods yesterday", "Vos mods hier")
    }
    .to_owned()
}

fn gains(language: Language, summary: &DailySummary) -> String {
    let since = summary
        .downloads_since
        .map_or_else(String::new, |day| format!(" {}", since(language, day)));
    format!(
        "+{}{since}, +{}",
        counted(
            language,
            Metric::Downloads,
            unsigned(summary.totals.downloads)
        ),
        counted(
            language,
            Metric::Endorsements,
            summary.totals.endorsements.into()
        ),
    )
}

/// `None` when neither kudos nor profile views went up, or when it is not known.
fn account_gains(language: Language, summary: &DailySummary) -> Option<String> {
    let gains = summary.account_gains?;
    let (kudos, views) = (unsigned(gains.kudos), unsigned(gains.profile_views));
    let views_noun = if language.is_plural(views) {
        language.pick("profile views", "vues du profil")
    } else {
        language.pick("profile view", "vue du profil")
    };
    let gained: Vec<_> = [(kudos, "kudos"), (views, views_noun)]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(count, noun)| format!("+{} {noun}", language.number(count)))
        .collect();
    let since = gains
        .since
        .map_or_else(String::new, |day| format!(" {}", since(language, day)));
    (!gained.is_empty()).then(|| format!("{}{since}", gained.join(", ")))
}

fn top_mod(language: Language, top: &ModDayStats) -> String {
    let label = language.pick("Most active: ", "Le plus actif : ");
    format!("{label}{}", top.reference.name)
}

fn endorsements(language: Language, mod_name: &str, members: &[String], total: u32) -> Message {
    let who = match members {
        [] => language.pick("Someone", "Quelqu'un").to_owned(),
        [only] => only.clone(),
        [first, second] => format!("{first} {} {second}", language.pick("and", "et")),
        [first, others @ ..] => format!(
            "{first} {} {}",
            language.pick("and", "et"),
            others_count(language, others.len() as u64)
        ),
    };
    let verb = if members.len() > 1 {
        language.pick("endorsed", "ont endorsé")
    } else {
        language.pick("endorsed", "a endorsé")
    };
    Message {
        title: mod_name.to_owned(),
        body: format!(
            "{who} {verb} {} ({})",
            language.pick("your mod", "votre mod"),
            counted(language, Metric::Endorsements, total.into())
        ),
    }
}

fn others_count(language: Language, count: u64) -> String {
    format!(
        "{} {}",
        language.number(count),
        language.pick("others", "autres")
    )
}

fn alert(language: Language, item: &ActivityItem) -> Message {
    let body = match &item.kind {
        ActivityKind::AlertTriggered {
            trigger,
            value,
            since,
        } => alert_body(language, trigger, *value, *since),
        ActivityKind::VideoAlertTriggered {
            trigger,
            value,
            previous,
        } => videos::alert_body(language, trigger, *value, previous.value),
        ActivityKind::Endorsement { member_name, .. } => member_name.clone(),
        ActivityKind::ModPublished => language.pick("Published", "Publié").to_owned(),
        ActivityKind::ModUpdated { version } => version.clone(),
    };
    let title = match &item.subject {
        ActivitySubject::Mod(reference) => reference.name.clone(),
        ActivitySubject::Video(reference) => reference.title.clone(),
    };
    Message { title, body }
}

fn alert_body(
    language: Language,
    trigger: &AlertTrigger,
    value: u64,
    first_day: Option<Date>,
) -> String {
    match trigger {
        AlertTrigger::DailyGain { metric, .. } => {
            let gain = counted(language, *metric, value);
            let period = first_day.map_or_else(
                || language.pick("today", "aujourd'hui").to_owned(),
                |day| since(language, day),
            );
            format!("+{gain} {period}")
        }
        AlertTrigger::TotalReached { metric, .. } | AlertTrigger::Milestone { metric } => {
            format!(
                "{} {}",
                language.pick("Just reached", "Vient d'atteindre"),
                counted(language, *metric, value)
            )
        }
        AlertTrigger::NewEndorsement => language
            .pick("New endorsement", "Nouvel endorsement")
            .to_owned(),
        AlertTrigger::VideoActivity { counter }
        | AlertTrigger::VideoTotalReached { counter, .. }
        | AlertTrigger::VideoMilestone { counter } => videos::counted(language, *counter, value),
    }
}

fn since(language: Language, day: Date) -> String {
    let day = day.strftime(language.pick("%Y-%m-%d", "%d/%m/%Y"));
    format!("{} {day}", language.pick("since", "depuis le"))
}

fn counted(language: Language, metric: Metric, count: u64) -> String {
    let plural = language.is_plural(count);
    let noun = match (metric, plural) {
        (Metric::Downloads, false) => language.pick("download", "téléchargement"),
        (Metric::Downloads, true) => language.pick("downloads", "téléchargements"),
        (Metric::Endorsements, false) => "endorsement",
        (Metric::Endorsements, true) => "endorsements",
    };
    format!("{} {noun}", language.number(count))
}

/// Nexus Mods sometimes lowers a counter: a loss is not worth a "+-3".
fn unsigned(gain: i64) -> u64 {
    u64::try_from(gain).unwrap_or(0)
}

#[cfg(test)]
pub mod tests;
