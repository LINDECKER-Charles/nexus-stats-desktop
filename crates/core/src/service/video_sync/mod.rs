//! Per-channel snapshots. A prior successful exchange is the common ancestor for changes to
//! selections and links. The caller keeps that ancestor with the paired device's private data.
mod merge;
mod read;
mod store;
mod validate;

use std::sync::Arc;

use jiff::civil::Date;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use super::StatsService;
use crate::domain::{Platform, VideoCounter, Visibility};
use crate::error::{CoreError, CoreResult};
use crate::storage::{account, channels};
use crate::videos::access;
use crate::{MAX_SNAPSHOT_BYTES, clock::Clock};

impl StatsService {
    /// The account and the local grant must both match. Neither credentials nor failures travel.
    pub async fn export_videos_sync(&self, member: u32, platform: Platform) -> CoreResult<Vec<u8>> {
        let clock = Arc::clone(&self.clock);
        self.db
            .read(move |conn| {
                let tx = conn.unchecked_transaction()?;
                let (_, snapshot) = current(&tx, member, platform, clock.as_ref())?;
                tx.commit()?;
                snapshot.check(member, platform, clock.as_ref())?;
                snapshot.encode()
            })
            .await
    }

    /// Does not create, reactivate or switch a channel. Reading and merging cannot race.
    pub async fn import_videos_sync(
        &self,
        member: u32,
        platform: Platform,
        raw: &[u8],
        base: Option<&[u8]>,
    ) -> CoreResult<()> {
        let (remote, base) = self.decode_video_pair(member, platform, raw, base).await?;
        let _read = self.reading_lock.lock().await;
        let clock = Arc::clone(&self.clock);
        let erased = self
            .db
            .write(move |tx| {
                let (id, local) = current(tx, member, platform, clock.as_ref())?;
                require(
                    local.external_id == remote.external_id
                        && base
                            .as_ref()
                            .is_none_or(|b| b.external_id == remote.external_id),
                )?;
                let merged = merge::combine(local, remote, base, clock.today())?;
                merged.check(member, platform, clock.as_ref())?;
                merged.encode()?;
                store::apply(tx, id, &merged)
            })
            .await?;
        if erased {
            self.db.scrub().await;
        }
        Ok(())
    }

    async fn decode_video_pair(
        &self,
        member: u32,
        platform: Platform,
        raw: &[u8],
        base: Option<&[u8]>,
    ) -> CoreResult<(Snapshot, Option<Snapshot>)> {
        require(
            raw.len() <= MAX_SNAPSHOT_BYTES && base.is_none_or(|b| b.len() <= MAX_SNAPSHOT_BYTES),
        )?;
        let (raw, base) = (raw.to_vec(), base.map(<[u8]>::to_vec));
        let clock = Arc::clone(&self.clock);
        crate::profiles::files::blocking(move || {
            let decode = |bytes: &[u8]| {
                let snapshot: Snapshot = serde_json::from_slice(bytes).map_err(|_| invalid())?;
                snapshot.check(member, platform, clock.as_ref())?;
                Ok::<_, CoreError>(snapshot)
            };
            Ok((decode(&raw)?, base.as_deref().map(decode).transpose()?))
        })
        .await
    }
}

fn current(
    conn: &Connection,
    member: u32,
    scope: Platform,
    clock: &dyn Clock,
) -> CoreResult<(i64, Snapshot)> {
    require(matches!(scope, Platform::Youtube | Platform::Tiktok))?;
    require(account::require(conn)?.account.member_id == member)?;
    let channel = channels::require(conn, scope)?;
    // A snapshot must never renew a withdrawn grant or restart its retention period.
    if access::erased_on(&channel, clock).is_some() {
        return Err(CoreError::NotConnected);
    }
    let id = channel.id;
    Ok((id, read::snapshot(conn, member, channel, clock.today())?))
}

fn invalid() -> CoreError {
    CoreError::InvalidInput("invalid or oversized video snapshot".to_owned())
}

fn require(condition: bool) -> CoreResult<()> {
    if condition { Ok(()) } else { Err(invalid()) }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Snapshot {
    version: u8,
    member: u32,
    scope: Platform,
    external_id: String,
    name: String,
    url: String,
    authorized_at: i64,
    last_read_at: Option<i64>,
    followers: Vec<Audience>,
    videos: Vec<Clip>,
}

impl Snapshot {
    fn encode(&self) -> CoreResult<Vec<u8>> {
        let bytes = serde_json::to_vec(self).map_err(|_| invalid())?;
        require(bytes.len() <= MAX_SNAPSHOT_BYTES)?;
        Ok(bytes)
    }
}

#[derive(Serialize, Deserialize, Eq, PartialEq, Ord, PartialOrd)]
#[serde(deny_unknown_fields)]
struct Audience {
    day: Date,
    followers: Option<u64>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Clip {
    external_id: String,
    url: String,
    title: String,
    description: String,
    thumbnail_url: Option<String>,
    visibility: Visibility,
    published_at: i64,
    missing_since: Option<Date>,
    followed: bool,
    mod_uids: Vec<String>,
    gains_until: Option<Date>,
    stats: Vec<Reading>,
    gains: Vec<Reading>,
    activity: Vec<Event>,
}

#[derive(Serialize, Deserialize, Eq, PartialEq, Ord, PartialOrd)]
#[serde(deny_unknown_fields)]
struct Reading {
    day: Date,
    views: Option<u64>,
    likes: Option<u64>,
    comments: Option<u64>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Event {
    occurred_at: i64,
    read: bool,
    kind: News,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields, rename_all = "camelCase")]
enum News {
    VideoAlertTriggered {
        trigger: Trigger,
        value: u64,
        previous: Previous,
    },
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Previous {
    value: u64,
    day: Date,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
enum Trigger {
    #[serde(rename = "videoActivity")]
    Activity { counter: VideoCounter },
    #[serde(rename = "videoTotalReached")]
    Total { counter: VideoCounter, value: u64 },
    #[serde(rename = "videoMilestone")]
    Milestone { counter: VideoCounter },
}
