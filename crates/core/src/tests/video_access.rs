//! What happens to a channel whose access fails, is lost, replaced or withdrawn.

use std::sync::Arc;

use rusqlite::Connection;

use super::fake_platforms::TOKEN;
use super::support::{AUTHOR, Gate, OTHER_AUTHOR, day};
use super::video_support::{FIRST, Studio, counts, remote_channel};
use crate::domain::{Channel, Platform};
use crate::error::{CoreError, CoreResult, ErrorCode};
use crate::videos::ReadingOutcome;

const YOUTUBE: Platform = Platform::Youtube;
const REFUSED: fn() -> CoreError = || CoreError::PlatformRefused("invalid_grant".to_owned());
const DOWN: fn() -> CoreError = || CoreError::Network("timed out".to_owned());

async fn channel(studio: &Studio) -> Channel {
    studio.world.service.channel(YOUTUBE).await.unwrap()
}

/// Error shown and day of the erasure.
async fn state(studio: &Studio) -> (Option<ErrorCode>, Option<String>) {
    let channel = channel(studio).await;
    let code = channel.last_error.map(|error| error.code);
    (code, channel.erased_on.map(|day| day.to_string()))
}

/// `v1` is followed and was read.
async fn followed() -> Studio {
    let studio = Studio::new().await;
    studio.follow("v1", &["a"]).await;
    studio.read_at(FIRST).await;
    studio
}

#[tokio::test]
async fn a_temporary_failure_changes_nothing() {
    let studio = followed().await;
    let before = studio.overview().await;
    studio.youtube().videos_error = Some(DOWN);
    studio.youtube().videos.clear();
    let failed = studio.try_read_at("2026-05-20T12:00:00Z").await;
    assert!(matches!(failed, Err(CoreError::Network(_))));
    assert_eq!(state(&studio).await, (Some(ErrorCode::Network), None));
    let after = studio.overview().await;
    assert_eq!(after.videos, before.videos);
    assert_eq!(
        after.channels[0].last_read_at,
        before.channels[0].last_read_at
    );

    studio.youtube().videos_error = None;
    studio.read_at("2026-05-20T12:02:00Z").await;
    assert_eq!(state(&studio).await, (None, None));
}

#[tokio::test]
async fn a_lost_access_is_erased_thirty_days_after_it_last_worked() {
    let studio = followed().await;
    studio.youtube().token_error = Some(REFUSED);
    let refused = studio.try_read_at("2026-03-12T12:00:00Z").await;
    assert!(matches!(refused, Err(CoreError::PlatformRefused(_))));
    let lost = (
        Some(ErrorCode::PlatformRefused),
        Some("2026-04-09".to_owned()),
    );
    assert_eq!(state(&studio).await, lost);

    // A network that is down meanwhile neither hides it nor puts it off.
    studio.youtube().token_error = Some(DOWN);
    drop(studio.try_read_at("2026-04-08T23:59:00Z").await);
    assert_eq!(state(&studio).await, lost);
    assert_eq!(studio.overview().await.videos.len(), 1);
    assert!(studio.youtube().forgotten.is_empty());

    let over = studio.try_read_at("2026-04-09T00:00:00Z").await;
    assert!(matches!(over, Err(CoreError::Network(_))));
    for table in [
        "channels",
        "channel_stats",
        "videos",
        "video_stats",
        "video_mods",
    ] {
        assert_eq!(studio.world.rows(table), 0, "{table}");
    }
    assert_eq!(studio.youtube().forgotten, [AUTHOR]);
    let gone = studio.world.service.channel(YOUTUBE).await;
    assert!(matches!(gone, Err(CoreError::NotConnected)));
}

#[tokio::test]
async fn a_refusal_met_after_thirty_days_erases_at_once() {
    let studio = followed().await;
    studio.youtube().token_error = Some(REFUSED);
    let refused = studio.try_read_at("2026-04-20T12:00:00Z").await;
    assert!(matches!(refused, Err(CoreError::PlatformRefused(_))));
    assert!(studio.overview().await.channels.is_empty());
}

#[tokio::test]
async fn an_access_missing_from_the_system_is_lost_as_well() {
    let studio = followed().await;
    studio.youtube().token_error = Some(|| CoreError::NotConnected);
    drop(studio.try_read_at("2026-03-12T12:00:00Z").await);
    let lost = (Some(ErrorCode::NotConnected), Some("2026-04-09".to_owned()));
    assert_eq!(state(&studio).await, lost);
}

#[tokio::test]
async fn giving_the_access_again_keeps_everything() {
    let studio = followed().await;
    let id = studio.id("v1").await;
    studio.youtube().token_error = Some(REFUSED);
    drop(studio.try_read_at("2026-04-01T12:00:00Z").await);
    studio.youtube().token_error = None;
    let mine = remote_channel("mine");
    let service = &studio.world.service;
    service.replace_channel(YOUTUBE, &mine).await.unwrap();
    assert_eq!(state(&studio).await, (None, None));

    studio.youtube().token_error = Some(REFUSED);
    drop(studio.try_read_at("2026-04-15T12:00:00Z").await);
    assert_eq!(channel(&studio).await.erased_on, Some(day("2026-05-01")));
    assert_eq!(studio.video("v1").await.reference.id, id);
    assert_eq!(studio.overview().await.videos.len(), 1);
}

#[tokio::test]
async fn another_account_of_the_platform_erases_the_former_one_only() {
    let studio = followed().await;
    studio.connect(Platform::Tiktok).await;
    let other = remote_channel("other");
    let service = &studio.world.service;
    service.replace_channel(YOUTUBE, &other).await.unwrap();
    assert!(studio.library().await.is_empty());
    let channel = channel(&studio).await;
    assert_eq!(
        (channel.name.as_str(), channel.last_read_at),
        ("Channel other", None)
    );
    assert_eq!(channel.followers.unwrap().value, 100);

    service.forget_channel(YOUTUBE).await.unwrap();
    service.forget_channel(YOUTUBE).await.unwrap();
    let left = service.connected_platforms().await.unwrap();
    assert_eq!(left, [Platform::Tiktok]);
}

#[tokio::test]
async fn an_access_to_another_account_records_nothing() {
    let studio = followed().await;
    studio.youtube().channel = remote_channel("other");
    let refused = studio.try_read_at("2026-03-12T12:00:00Z").await;
    assert!(matches!(refused, Err(CoreError::PlatformRefused(_))));
    assert_eq!(channel(&studio).await.name, "Channel mine");
}

#[tokio::test]
async fn followers_that_are_hidden_are_unknown() {
    let studio = Studio::new().await;
    let followers = async |now: &str, followers| {
        studio.youtube().channel.followers = followers;
        studio.read_at(now).await;
        channel(&studio).await.followers
    };
    assert_eq!(followers("2026-03-11T12:00:00Z", None).await, None);
    let shown = followers("2026-03-12T12:00:00Z", Some(90)).await.unwrap();
    let previous = shown.previous.unwrap();
    assert_eq!(
        (shown.value, previous.value, previous.day),
        (90, 100, day("2026-03-10"))
    );
}

/// Changes something while the videos are being listed.
pub async fn meanwhile(
    studio: &Studio,
    change: impl Future<Output = ()>,
) -> CoreResult<ReadingOutcome> {
    let gate = Arc::new(Gate::default());
    let youtube = studio.connections.on(YOUTUBE);
    *youtube.gate.lock().unwrap() = Some(Arc::clone(&gate));
    let change = async {
        gate.entered.notified().await;
        change.await;
        // A reading that is refused asks a second time.
        *youtube.gate.lock().unwrap() = None;
        gate.leave.notify_one();
    };
    let connections = studio.connections.as_ref();
    let reading = studio
        .world
        .service
        .uninterruptible_reading(YOUTUBE, connections);
    let (outcome, ()) = tokio::join!(reading, change);
    outcome
}

#[tokio::test]
async fn a_reading_never_lands_on_another_channel_or_account() {
    let studio = followed().await;
    let service = &studio.world.service;
    let other = remote_channel("other");
    let replaced = meanwhile(&studio, async {
        service.replace_channel(YOUTUBE, &other).await.unwrap();
    });
    assert!(matches!(replaced.await, Err(CoreError::NotConnected)));
    assert!(studio.library().await.is_empty());
    assert_eq!(state(&studio).await, (None, None), "nor does its failure");

    studio.youtube().channel = other;
    let forgotten = meanwhile(&studio, async {
        service.forget_channel(YOUTUBE).await.unwrap();
    });
    assert!(matches!(forgotten.await, Err(CoreError::NotConnected)));

    let studio = followed().await;
    let service = &studio.world.service;
    let tracked = meanwhile(&studio, studio.world.track(OTHER_AUTHOR));
    assert!(matches!(tracked.await, Err(CoreError::NotTracking)));
    assert_eq!(studio.world.rows("videos"), 0);
    service.close().await;
}

#[tokio::test]
async fn a_failure_of_the_former_access_does_not_mark_the_new_one() {
    let studio = followed().await;
    studio.world.clock.set("2026-03-12T12:00:00Z");
    studio.youtube().videos_error = Some(REFUSED);
    let service = &studio.world.service;
    let mine = remote_channel("mine");
    let outcome = meanwhile(&studio, async {
        service.replace_channel(YOUTUBE, &mine).await.unwrap();
    });
    assert!(outcome.await.is_err());
    assert_eq!(state(&studio).await, (None, None));
}

#[tokio::test]
async fn a_video_followed_during_a_reading_gets_its_first_figures() {
    let studio = Studio::new().await;
    let outcome = meanwhile(&studio, async {
        studio.follow("v1", &[]).await;
    });
    outcome.await.unwrap();
    let views = studio.video("v1").await.figures.views.unwrap();
    assert_eq!(views.value, 1_000);
}

/// Everything stored, as text.
fn dump(conn: &Connection) -> String {
    let mut tables = conn
        .prepare("SELECT name FROM sqlite_schema WHERE type = 'table'")
        .unwrap();
    let names = tables.query_map([], |row| row.get::<_, String>(0)).unwrap();
    let mut dump = String::new();
    for name in names.map(Result::unwrap) {
        let mut statement = conn.prepare(&format!("SELECT * FROM {name}")).unwrap();
        let width = statement.column_count();
        let mut rows = statement.query([]).unwrap();
        while let Some(row) = rows.next().unwrap() {
            for index in 0..width {
                let value = row.get_ref(index).unwrap();
                dump.push_str(value.as_str().unwrap_or_default());
                dump.push('\n');
            }
        }
    }
    dump
}

#[tokio::test]
async fn the_access_is_written_nowhere() {
    let studio = followed().await;
    studio
        .see("2026-03-11T12:00:00Z", "v1", counts(1, 99, 9))
        .await;
    studio.youtube().videos_error = Some(REFUSED);
    let error = studio.read(YOUTUBE).await.unwrap_err();
    let stored = dump(&studio.world.open_database());
    assert!(
        stored.contains("invalid_grant"),
        "the dump sees the failures"
    );
    let overview = studio.overview().await;
    let shown = serde_json::to_string(&overview).unwrap();
    for text in [stored, shown, format!("{error} {error:?} {overview:?}")] {
        assert!(!text.contains(TOKEN));
    }
}
