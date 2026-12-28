#[cfg(target_os = "linux")]
mod linux;
mod messages;
#[cfg(target_os = "linux")]
use linux::Ticket;
#[cfg(target_os = "linux")]
pub use linux::dismiss_read;
#[cfg(not(target_os = "linux"))]
#[derive(Clone)]
struct Ticket;

#[cfg(any(windows, target_os = "linux"))]
mod pictures;

use nexus_stats_core::domain::Settings;
use nexus_stats_core::{Notice, ProfileDigest};
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

use crate::language::Language;
use messages::Message;

/// Beyond this, a synchronisation ends with a single "and N more" instead of a pile of toasts.
const MAX_PER_SYNC: usize = 4;

/// `profile` is the name to show when several are followed.
pub fn show_notices(
    app: &AppHandle,
    settings: &Settings,
    member: u32,
    profile: Option<&str>,
    notices: &[Notice],
) {
    if !settings.notifications_enabled {
        return;
    }
    let language = Language::resolve(settings.language);
    #[cfg(target_os = "linux")]
    let ticket = linux::ticket(member);
    #[cfg(not(target_os = "linux"))]
    let ticket = {
        let _ = member;
        Ticket
    };
    for (index, message) in batch(language, notices).into_iter().enumerate() {
        #[cfg(any(windows, target_os = "linux"))]
        if (notices.len() <= MAX_PER_SYNC || index < MAX_PER_SYNC - 1)
            && let Notice::Alert(item) = &notices[index]
            && let nexus_stats_core::domain::ActivitySubject::Video(video) = &item.subject
        {
            pictures::queue(
                ticket.clone(),
                app.clone(),
                message.about(profile),
                video.clone(),
            );
            continue;
        }
        #[cfg(not(any(windows, target_os = "linux")))]
        let _ = index;
        send_alert(app, &message.about(profile), &ticket);
    }
}

/// `followed` tells whether profiles have to be named: how many there are, those left out included.
pub fn show_digests(
    app: &AppHandle,
    settings: &Settings,
    digests: &[ProfileDigest],
    followed: usize,
) {
    if !settings.notifications_enabled {
        return;
    }
    let language = Language::resolve(settings.language);
    for message in messages::digests::sum_up(language, digests, followed) {
        send(app, &message);
    }
}

/// Sent even when notifications are off: the user just asked for it.
pub fn show_test(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    try_send(app, &messages::test(Language::resolve(settings.language)))
}

fn batch(language: Language, notices: &[Notice]) -> Vec<Message> {
    if notices.len() <= MAX_PER_SYNC {
        return notices
            .iter()
            .map(|notice| messages::notice(language, notice))
            .collect();
    }
    let (shown, folded) = notices.split_at(MAX_PER_SYNC - 1);
    let mut batch: Vec<_> = shown
        .iter()
        .map(|notice| messages::notice(language, notice))
        .collect();
    batch.push(messages::overflow(language, folded.len()));
    batch
}

fn send_alert(app: &AppHandle, message: &Message, ticket: &Ticket) {
    #[cfg(target_os = "linux")]
    {
        let mut alert = notify_rust::Notification::new();
        alert
            .appname(&app.package_info().name)
            .summary(&message.title)
            .body(&plain(&message.body));
        if linux::publish(ticket, &alert).is_err() {
            log::warn!("could not show profile notification");
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = ticket;
        send(app, message);
    }
}

fn send(app: &AppHandle, message: &Message) {
    if let Err(error) = try_send(app, message) {
        log::warn!("could not show a notification: {error}");
    }
}

fn try_send(app: &AppHandle, message: &Message) -> Result<(), String> {
    app.notification()
        .builder()
        .title(&message.title)
        .body(plain(&message.body))
        .show()
        .map_err(|error| error.to_string())
}

/// Notification servers on Linux read the body as markup, and mod names are free text.
fn plain(body: &str) -> String {
    if cfg!(target_os = "linux") {
        escape_markup(body)
    } else {
        body.to_owned()
    }
}

fn escape_markup(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use messages::tests::endorsements;

    #[test]
    fn shows_every_notice_when_there_are_few() {
        let notices = vec![endorsements(&["Ada"], 1); MAX_PER_SYNC];
        assert_eq!(batch(Language::En, &notices).len(), MAX_PER_SYNC);
    }

    #[test]
    fn a_profile_is_named_in_the_title_only_when_asked() {
        let message = messages::notice(Language::En, &endorsements(&["Ada"], 1));
        assert_eq!(message.clone().about(None), message);
        let named = message.clone().about(Some("Some Author"));
        assert_eq!(named.title, "Some Author · Better Lanterns");
        assert_eq!(named.body, message.body);
    }

    #[test]
    fn names_cannot_carry_markup() {
        assert_eq!(
            escape_markup("Swords & <b>Shields</b>"),
            "Swords &amp; &lt;b&gt;Shields&lt;/b&gt;"
        );
    }

    #[test]
    fn folds_the_notices_beyond_the_limit() {
        let notices = vec![endorsements(&["Ada"], 1); 10];
        let batch = batch(Language::En, &notices);
        assert_eq!(batch.len(), MAX_PER_SYNC);
        assert_eq!(batch[MAX_PER_SYNC - 1].title, "7 more updates");
    }
}
