//! Videos of the author, read on the platforms where they are published.

use std::sync::Arc;

use super::StatsService;
use crate::domain::{Channel, ModVideos, Platform, Video, VideoHistory, VideoLink, VideosOverview};
use crate::error::{CoreError, CoreResult};
use crate::platforms::{Connections, RemoteChannel};
use crate::queries;
use crate::storage::{channels, videos};
use crate::videos::{self as reading, ReadingOutcome};

impl StatsService {
    pub async fn videos(&self) -> CoreResult<VideosOverview> {
        self.view(queries::videos::overview).await
    }

    /// Every video of the channels, followed or not.
    pub async fn video_library(&self) -> CoreResult<Vec<Video>> {
        self.view(queries::videos::library).await
    }

    pub async fn video_history(&self, video_id: i64) -> CoreResult<VideoHistory> {
        self.view(move |conn, clock| queries::videos::history(conn, clock, video_id))
            .await
    }

    pub async fn mod_videos(&self, mod_uid: &str) -> CoreResult<ModVideos> {
        let uid = mod_uid.to_owned();
        self.view(move |conn, clock| queries::videos::of_mod(conn, clock, &uid))
            .await
    }

    /// Follows each video and replaces its mods. All or nothing. Tells whether one was not followed
    /// before: its figures are unknown until the next reading.
    pub async fn follow_videos(&self, links: Vec<VideoLink>) -> CoreResult<bool> {
        self.write_tracked(move |tx| {
            let mut has_new = false;
            for VideoLink { video_id, mod_uids } in &links {
                has_new |= videos::follow(tx, *video_id, mod_uids)?;
            }
            Ok(has_new)
        })
        .await
    }

    /// Erases their figures and what they were linked to. All or nothing.
    pub async fn unfollow_videos(&self, video_ids: Vec<i64>) -> CoreResult<()> {
        self.write_tracked(move |tx| {
            video_ids
                .iter()
                .try_for_each(|id| videos::unfollow(tx, *id))
        })
        .await
    }

    /// Whether a followed video was never read. An agent follows some without reading them.
    pub(crate) async fn awaits_figures(&self) -> CoreResult<bool> {
        self.read_tracked(videos::awaits_figures).await
    }

    /// Platforms with a channel, in the order they were connected.
    pub async fn connected_platforms(&self) -> CoreResult<Vec<Platform>> {
        self.read_tracked(|conn| {
            let channels = channels::all(conn)?;
            Ok(channels.iter().map(|channel| channel.platform).collect())
        })
        .await
    }

    /// Opaque identifier to match against the server before associating a remote grant.
    pub async fn channel_identity(&self, platform: Platform) -> CoreResult<String> {
        self.read_tracked(move |conn| Ok(channels::require(conn, platform)?.external_id))
            .await
    }

    /// Fails with `NotConnected` when the platform has none.
    pub async fn channel(&self, platform: Platform) -> CoreResult<Channel> {
        self.view(move |conn, clock| queries::videos::channel(conn, clock, platform))
            .await
    }

    /// A remote association must never overwrite a local connection made concurrently.
    pub async fn attach_shared_channel(
        &self,
        platform: Platform,
        remote: &RemoteChannel,
    ) -> CoreResult<bool> {
        let (clock, remote) = (Arc::clone(&self.clock), remote.clone());
        self.write_tracked(move |tx| {
            match channels::require(tx, platform) {
                Ok(_) => return Ok(false),
                Err(CoreError::NotConnected) => {}
                Err(error) => return Err(error),
            }
            channels::replace(tx, platform, &remote, clock.now())?;
            let id = channels::require(tx, platform)?.id;
            channels::record_followers(tx, id, clock.today(), remote.followers)?;
            Ok(true)
        })
        .await
    }

    /// The user just gave access to this account. The one that was already connected keeps
    /// everything; another one takes its place, and what was read on the former is erased.
    pub async fn replace_channel(
        &self,
        platform: Platform,
        remote: &RemoteChannel,
    ) -> CoreResult<()> {
        let (clock, remote) = (Arc::clone(&self.clock), remote.clone());
        self.write_tracked(move |tx| {
            channels::replace(tx, platform, &remote, clock.now())?;
            let id = channels::require(tx, platform)?.id;
            channels::record_followers(tx, id, clock.today(), remote.followers)
        })
        .await?;
        self.db.scrub().await;
        Ok(())
    }

    /// Erases everything read on the platform. The access itself belongs to `Connections`.
    pub async fn forget_channel(&self, platform: Platform) -> CoreResult<()> {
        self.write_tracked(move |tx| channels::erase(tx, platform))
            .await?;
        self.db.scrub().await;
        Ok(())
    }

    /// Reads the channel and all its videos, then evaluates the rules. Waits for the reading in
    /// progress. A failure is kept on the channel; see `VideoCoordinator` for when to try again.
    pub async fn read_channel(
        &self,
        platform: Platform,
        connections: &dyn Connections,
        unlisted: bool,
    ) -> CoreResult<ReadingOutcome> {
        let _running = self.reading_lock.lock().await;
        // Listens before the account is read, so no change can slip in between.
        let tracking_changed = self.tracking_changed.notified();
        let clock = Arc::clone(&self.clock);
        tokio::select! {
            outcome = reading::read(&self.db, connections, clock, platform, unlisted) => outcome,
            () = tracking_changed => Err(CoreError::NotTracking),
        }
    }

    /// Leaves the check made by the final transaction as the only protection.
    #[cfg(test)]
    pub(crate) async fn uninterruptible_reading(
        &self,
        platform: Platform,
        connections: &dyn Connections,
    ) -> CoreResult<ReadingOutcome> {
        reading::read(
            &self.db,
            connections,
            Arc::clone(&self.clock),
            platform,
            true,
        )
        .await
    }
}
