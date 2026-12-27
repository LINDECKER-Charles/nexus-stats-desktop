//! When the videos are read, apart from the synchronisations.

use std::sync::Arc;

use super::fake_platforms::FakeConnections;
use super::profile_support::{Installation, NOW, Running, Told};
use super::support::{AUTHOR, Gate, OTHER_AUTHOR, at};
use super::video_support::{counts, link, remote_channel, remote_video};
use crate::domain::{Platform, SyncStatus};
use crate::error::{CoreError, ErrorCode};
use crate::scheduling::VideoCoordinator;

const YOUTUBE: Platform = Platform::Youtube;
const TIKTOK: Platform = Platform::Tiktok;
const DOWN: fn() -> CoreError = || CoreError::Network("timed out".to_owned());

pub struct Studios {
    pub installation: Installation,
    pub running: Running,
    pub connections: Arc<FakeConnections>,
    pub videos: Arc<VideoCoordinator>,
}

impl Studios {
    /// Two profiles, each with the same `YouTube` channel and a video.
    pub async fn new() -> Self {
        let installation = Installation::new(NOW);
        let profiles = installation.with_two_profiles().await;
        let running = Running::start(&installation, profiles).await;
        let connections = Arc::new(FakeConnections::default());
        let videos = VideoCoordinator::new(
            Arc::clone(&running.profiles),
            connections.clone(),
            installation.clock.clone(),
            running.witness.clone(),
        );
        let studios = Self {
            installation,
            running,
            connections,
            videos: Arc::new(videos),
        };
        let listed = vec![remote_video("v1", counts(1, 1, 1))];
        studios.connections.on(YOUTUBE).remote().videos = listed;
        for member_id in [AUTHOR, OTHER_AUTHOR] {
            studios.connect(member_id, YOUTUBE).await;
        }
        studios
    }

    async fn connect(&self, member_id: u32, platform: Platform) {
        let service = self.running.profiles.service(member_id).await.unwrap();
        let channel = remote_channel("mine");
        service.replace_channel(platform, &channel).await.unwrap();
    }

    /// Profiles read since the last call, in order.
    fn readings(&self, platform: Platform) -> Vec<u32> {
        std::mem::take(&mut self.connections.on(platform).remote().readings)
    }

    pub async fn readings_at(&self, now: &str, platform: Platform) -> Vec<u32> {
        self.installation.clock.set(now);
        self.videos.read_due().await;
        self.readings(platform)
    }

    pub fn told(&self) -> Vec<Told> {
        self.running.witness.take()
    }
}

#[tokio::test]
async fn every_profile_is_read_at_the_interval_of_the_settings() {
    let studios = Studios::new().await;
    let both = [AUTHOR, OTHER_AUTHOR];
    assert_eq!(studios.readings_at(NOW, YOUTUBE).await, both);
    assert_eq!(studios.told(), both.map(Told::Data));
    assert!(
        studios
            .readings_at("2026-03-10T12:29:00Z", YOUTUBE)
            .await
            .is_empty()
    );
    assert_eq!(
        studios.readings_at("2026-03-10T12:30:00Z", YOUTUBE).await,
        both
    );

    let mut settings = studios.running.profiles.settings();
    settings.sync_interval_minutes = 60;
    let profiles = &studios.running.profiles;
    profiles.update_settings(settings).await.unwrap();
    studios.videos.reschedule();
    assert!(
        studios
            .readings_at("2026-03-10T13:29:00Z", YOUTUBE)
            .await
            .is_empty()
    );
    assert_eq!(
        studios.readings_at("2026-03-10T13:30:00Z", YOUTUBE).await,
        both
    );
}

#[tokio::test]
async fn a_failure_only_delays_its_own_channel_and_no_synchronisation() {
    let studios = Studios::new().await;
    studios.connect(AUTHOR, TIKTOK).await;
    studios.connections.on(YOUTUBE).remote().token_error = Some(DOWN);
    studios.videos.read_due().await;
    assert_eq!(studios.readings(TIKTOK), [AUTHOR]);
    assert_eq!(studios.readings(YOUTUBE), [AUTHOR, OTHER_AUTHOR]);
    let told = studios.told();
    assert!(
        told.iter().all(|event| matches!(event, Told::Data(_))),
        "{told:?}"
    );
    let service = studios.running.profiles.service(AUTHOR).await.unwrap();
    let error = service.channel(YOUTUBE).await.unwrap().last_error.unwrap();
    assert_eq!(error.code, ErrorCode::Network);

    let status = studios.running.coordinator.status(AUTHOR);
    assert_eq!(
        status,
        SyncStatus::default(),
        "due at once, without an error"
    );
    assert!(studios.running.coordinator.sync_due().await);

    assert!(
        studios
            .readings_at("2026-03-10T12:01:59Z", YOUTUBE)
            .await
            .is_empty()
    );
    assert_eq!(
        studios
            .readings_at("2026-03-10T12:02:00Z", YOUTUBE)
            .await
            .len(),
        2
    );
    assert!(
        studios
            .readings_at("2026-03-10T12:05:00Z", YOUTUBE)
            .await
            .is_empty()
    );
    assert_eq!(
        studios
            .readings_at("2026-03-10T12:06:00Z", YOUTUBE)
            .await
            .len(),
        2
    );
    assert!(studios.readings(TIKTOK).is_empty());
}

#[tokio::test]
async fn a_rate_limit_is_obeyed_without_holding_nexus_mods_back() {
    let studios = Studios::new().await;
    studios.connections.on(YOUTUBE).remote().videos_error = Some(|| CoreError::RateLimited {
        retry_after_secs: Some(7_200),
    });
    studios.videos.read_due().await;
    studios.readings(YOUTUBE);
    assert!(
        studios
            .readings_at("2026-03-10T13:59:00Z", YOUTUBE)
            .await
            .is_empty()
    );
    let coordinator = &studios.running.coordinator;
    assert!(coordinator.sync_due().await);
    let next = coordinator.status(AUTHOR).next_sync_at;
    assert_eq!(next, Some(at("2026-03-10T14:29:00Z")));
    assert_eq!(
        studios
            .readings_at("2026-03-10T14:00:00Z", YOUTUBE)
            .await
            .len(),
        2
    );
}

#[tokio::test]
async fn nexus_mods_being_down_does_not_delay_the_videos() {
    let studios = Studios::new().await;
    studios.installation.api.remote().mods_error = Some(|| CoreError::RateLimited {
        retry_after_secs: Some(7_200),
    });
    studios.running.coordinator.sync_due().await;
    assert_eq!(studios.readings_at(NOW, YOUTUBE).await.len(), 2);
}

#[tokio::test]
async fn the_user_gets_the_first_failure_once_everything_was_tried() {
    let studios = Studios::new().await;
    studios.connect(AUTHOR, TIKTOK).await;
    studios.connections.on(YOUTUBE).remote().token_error = Some(DOWN);
    let failed = studios.videos.read(AUTHOR).await;
    assert!(matches!(failed, Err(CoreError::Network(_))));
    assert_eq!(studios.readings(TIKTOK), [AUTHOR]);
    studios.connections.on(YOUTUBE).remote().token_error = None;
    studios.videos.read(AUTHOR).await.unwrap();
    // A reading asked by the user counts for the schedule.
    studios.readings(YOUTUBE);
    let read = studios.readings_at("2026-03-10T12:10:00Z", YOUTUBE).await;
    assert_eq!(read, [OTHER_AUTHOR]);
    assert!(matches!(
        studios.videos.read(9).await,
        Err(CoreError::NotTracking)
    ));
}

#[tokio::test]
async fn what_the_rules_announce_is_told() {
    let studios = Studios::new().await;
    studios.videos.read_due().await;
    let service = studios.running.profiles.service(AUTHOR).await.unwrap();
    let id = service.video_library().await.unwrap()[0].reference.id;
    service.follow_videos(vec![link(id, &[])]).await.unwrap();
    studios.videos.read(AUTHOR).await.unwrap();
    studios.told();
    let likes = counts(1, 5, 1);
    studios.connections.on(YOUTUBE).remote().get("v1").counts = likes;
    studios.videos.read(AUTHOR).await.unwrap();
    assert_eq!(studios.told(), [Told::Data(AUTHOR), Told::Found(AUTHOR, 1)]);
}

#[tokio::test]
async fn one_reading_at_a_time_and_the_user_goes_first() {
    let studios = Studios::new().await;
    let gate = Arc::new(Gate::default());
    let youtube = studios.connections.on(YOUTUBE);
    *youtube.gate.lock().unwrap() = Some(Arc::clone(&gate));
    let videos = Arc::clone(&studios.videos);
    let background = tokio::spawn(async move { videos.read_due().await });
    gate.entered.notified().await;

    let videos = Arc::clone(&studios.videos);
    let wanted = tokio::spawn(async move { videos.read(OTHER_AUTHOR).await });
    tokio::task::yield_now().await;
    studios.videos.read_due().await;
    assert_eq!(studios.readings(YOUTUBE), [AUTHOR]);
    gate.leave.notify_one();
    gate.entered.notified().await;
    background.await.unwrap();
    gate.leave.notify_one();
    wanted.await.unwrap().unwrap();
    assert_eq!(studios.readings(YOUTUBE), [OTHER_AUTHOR], "once");
}

#[tokio::test]
async fn a_removed_profile_leaves_no_access_behind() {
    let studios = Studios::new().await;
    let gate = Arc::new(Gate::default());
    let youtube = studios.connections.on(YOUTUBE);
    *youtube.gate.lock().unwrap() = Some(Arc::clone(&gate));
    let videos = Arc::clone(&studios.videos);
    let reading = tokio::spawn(async move { videos.read(AUTHOR).await });
    gate.entered.notified().await;
    studios.told();
    // Does not wait for the platform.
    studios.videos.forget(AUTHOR).await.unwrap();
    studios.running.profiles.remove(AUTHOR).await.unwrap();
    assert!(matches!(
        reading.await.unwrap(),
        Err(CoreError::NotTracking)
    ));
    studios.videos.removed(AUTHOR).await;
    assert!(studios.told().is_empty());
    for platform in Platform::ALL {
        let forgotten = studios.connections.on(platform).remote().forgotten.clone();
        assert_eq!(forgotten.last(), Some(&AUTHOR));
        assert!(!forgotten.contains(&OTHER_AUTHOR));
    }
    *youtube.gate.lock().unwrap() = None;
    studios.readings(YOUTUBE);
    assert_eq!(studios.readings_at(NOW, YOUTUBE).await, [OTHER_AUTHOR]);
}
