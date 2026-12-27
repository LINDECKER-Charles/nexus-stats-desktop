//! Figures typed by the user: posts, social accounts and videos.

use std::sync::Arc;

use rusqlite::Transaction;

use super::StatsService;
use crate::clock::Clock;
use crate::domain::{
    ModPostsReading, ModVideos, Platform, SocialAccount, SocialAccountDraft, SocialOverview, Video,
    VideoCounts, VideoDraft, VideoPreview, VideoReading,
};
use crate::error::{CoreError, CoreResult};
use crate::nexus::RemoteVideo;
use crate::queries;
use crate::social::links;
use crate::storage::{mods, posts, social_accounts, videos};
use crate::validation;

impl StatsService {
    pub async fn social_overview(&self) -> CoreResult<SocialOverview> {
        self.view(queries::social::overview).await
    }

    pub async fn mod_videos(&self, mod_uid: &str) -> CoreResult<ModVideos> {
        let mod_uid = mod_uid.to_owned();
        self.view(move |conn, clock| queries::videos::of_mod(conn, clock, &mod_uid))
            .await
    }

    /// Creates the account when `id` is `None`, replaces it otherwise.
    pub async fn save_social_account(
        &self,
        id: Option<i64>,
        draft: SocialAccountDraft,
    ) -> CoreResult<SocialAccount> {
        let link = links::account(&draft.url)?;
        let typed = draft.name.trim();
        let name = validation::label(if typed.is_empty() { &link.name } else { typed })?;
        self.change(move |tx, clock| {
            let id = match id {
                Some(id) => {
                    social_accounts::replace(tx, id, &link, &name)?;
                    id
                }
                None => social_accounts::insert(tx, &link, &name)?,
            };
            queries::social::account(tx, clock, id)
        })
        .await
    }

    pub async fn delete_social_account(&self, id: i64) -> CoreResult<()> {
        self.write_tracked(move |tx| social_accounts::delete(tx, id))
            .await
    }

    pub async fn record_followers(&self, account_id: i64, followers: u64) -> CoreResult<()> {
        validation::typed_count(followers)?;
        self.change(move |tx, clock| {
            social_accounts::find(tx, account_id)?;
            social_accounts::record_followers(tx, account_id, clock.today(), followers)
        })
        .await
    }

    /// What can be told of a link without any request: `title` is left to be found.
    pub async fn recognise_video(&self, link: &str) -> CoreResult<VideoPreview> {
        let link = links::video(link)?;
        self.view(move |conn, clock| {
            let known = videos::identify(conn, &link)?
                .map(|id| queries::videos::one(conn, clock, id))
                .transpose()?;
            Ok(VideoPreview {
                platform: link.platform,
                url: link.url,
                title: known.as_ref().map(|video| video.title.clone()),
                thumbnail_url: known.as_ref().and_then(|video| video.thumbnail_url.clone()),
                known,
            })
        })
        .await
    }

    /// Completes a preview with what Nexus Mods knows of the video, for the only platform it reads.
    pub async fn complete_preview(&self, preview: VideoPreview) -> CoreResult<VideoPreview> {
        if preview.known.is_some() || preview.platform != Platform::Youtube {
            return Ok(preview);
        }
        let RemoteVideo {
            title,
            thumbnail_url,
        } = self.api.external_video(&preview.url).await?;
        Ok(VideoPreview {
            title: validation::shortened_label(&title),
            thumbnail_url: thumbnail_url.as_deref().and_then(links::thumbnail),
            ..preview
        })
    }

    /// Creates the video when `id` is `None`, replaces it otherwise.
    pub async fn save_video(&self, id: Option<i64>, draft: VideoDraft) -> CoreResult<Video> {
        let link = links::video(&draft.url)?;
        let description = videos::Description {
            title: validation::label(&draft.title)?,
            thumbnail_url: draft.thumbnail_url.as_deref().and_then(links::thumbnail),
            published_on: draft.published_on,
            account_id: draft.account_id,
        };
        validation::video_counts(&draft.counts)?;
        self.change(move |tx, clock| {
            require_account_on(tx, description.account_id, link.platform)?;
            for uid in &draft.mod_uids {
                require_mod(tx, uid)?;
            }
            let id = match id {
                Some(id) => {
                    videos::replace(tx, id, &link, &description)?;
                    id
                }
                None => videos::insert(tx, &link, &description)?,
            };
            videos::attach(tx, id, &draft.mod_uids)?;
            record_counts(tx, clock, id, &draft.counts)?;
            queries::videos::one(tx, clock, id)
        })
        .await
    }

    pub async fn delete_video(&self, id: i64) -> CoreResult<()> {
        self.write_tracked(move |tx| videos::delete(tx, id)).await
    }

    /// All or nothing, for the current day.
    pub async fn record_video_stats(&self, readings: Vec<VideoReading>) -> CoreResult<()> {
        for reading in &readings {
            validation::video_counts(&reading.counts)?;
        }
        self.change(move |tx, clock| {
            for VideoReading { video_id, counts } in &readings {
                queries::videos::one(tx, clock, *video_id)?;
                record_counts(tx, clock, *video_id, counts)?;
            }
            Ok(())
        })
        .await
    }

    /// All or nothing, for the current day.
    pub async fn record_mod_posts(&self, readings: Vec<ModPostsReading>) -> CoreResult<()> {
        for reading in &readings {
            validation::typed_count(reading.posts)?;
        }
        self.change(move |tx, clock| {
            for ModPostsReading { mod_uid, posts } in &readings {
                require_mod(tx, mod_uid)?;
                posts::record(tx, mod_uid, clock.today(), *posts)?;
            }
            Ok(())
        })
        .await
    }

    /// Writes what depends on the local calendar.
    async fn change<T, F>(&self, change: F) -> CoreResult<T>
    where
        T: Send + 'static,
        F: FnOnce(&Transaction<'_>, &dyn Clock) -> CoreResult<T> + Send + 'static,
    {
        let clock = Arc::clone(&self.clock);
        self.write_tracked(move |tx| change(tx, clock.as_ref()))
            .await
    }
}

/// A row without any number would pass for a reading.
fn record_counts(
    tx: &Transaction<'_>,
    clock: &dyn Clock,
    video_id: i64,
    counts: &VideoCounts,
) -> CoreResult<()> {
    if *counts == VideoCounts::default() {
        return Ok(());
    }
    videos::record(tx, video_id, clock.today(), counts)
}

fn require_mod(tx: &Transaction<'_>, uid: &str) -> CoreResult<()> {
    mods::reference(tx, uid)?
        .map(drop)
        .ok_or_else(|| CoreError::ModNotFound(uid.to_owned()))
}

fn require_account_on(
    tx: &Transaction<'_>,
    account_id: Option<i64>,
    platform: Platform,
) -> CoreResult<()> {
    match account_id {
        Some(id) if social_accounts::find(tx, id)?.platform != platform => Err(
            CoreError::InvalidInput("the account is on another platform".to_owned()),
        ),
        _ => Ok(()),
    }
}
