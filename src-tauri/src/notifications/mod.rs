mod messages;

use nexus_stats_core::Notice;
use nexus_stats_core::domain::{DailySummary, Settings};
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

use crate::language::Language;
use messages::Message;

/// Beyond this, a synchronisation ends with a single "and N more" instead of a pile of toasts.
const MAX_PER_SYNC: usize = 4;

pub fn show_notices(app: &AppHandle, settings: &Settings, notices: &[Notice]) {
    if !settings.notifications_enabled {
        return;
    }
    let language = Language::resolve(settings.language);
    for message in batch(language, notices) {
        send(app, &message);
    }
}

pub fn show_digest(app: &AppHandle, settings: &Settings, summary: &DailySummary) {
    if settings.notifications_enabled {
        let language = Language::resolve(settings.language);
        send(app, &messages::digest(language, summary));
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
