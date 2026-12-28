//! One reading of the videos of a channel: everything is asked to the platform, then recorded in a
//! single transaction. Apart from the synchronisation with Nexus Mods, which knows nothing of it.

pub mod access;
mod collect;
mod record;
pub mod suggestions;
mod words;

use std::sync::Arc;

use rusqlite::Connection;

use crate::clock::Clock;
use crate::domain::Platform;
use crate::error::{CoreError, CoreResult};
use crate::platforms::Connections;
use crate::storage::channels::{self, StoredChannel};
use crate::storage::videos::{self, FollowedVideo};
use crate::storage::{Database, account};
use crate::sync::Notice;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadingOutcome {
    pub notices: Vec<Notice>,
    /// Delay that the platform asked for while refusing the gains, which are optional.
    pub retry_after_secs: Option<u64>,
}

/// What a reading is about, as it was before the requests.
struct Target {
    tracking_id: i64,
    member_id: u32,
    channel: StoredChannel,
    followed: Vec<FollowedVideo>,
    /// Whether unlisted videos are read.
    unlisted: bool,
}

impl Target {
    fn load(conn: &Connection, platform: Platform, unlisted: bool) -> CoreResult<Self> {
        let tracking = account::require(conn)?;
        let channel = channels::require(conn, platform)?;
        Ok(Self {
            tracking_id: tracking.id,
            member_id: tracking.account.member_id,
            followed: videos::followed(conn, channel.id)?,
            channel,
            unlisted,
        })
    }

    /// The account or the channel may have been replaced or erased while the requests were in
    /// flight: what they brought belongs to nobody any more.
    fn current_channel(&self, conn: &Connection) -> CoreResult<StoredChannel> {
        if account::require(conn)?.id != self.tracking_id {
            return Err(CoreError::NotTracking);
        }
        let channel = channels::require(conn, self.channel.platform)?;
        if channel.id != self.channel.id {
            return Err(CoreError::NotConnected);
        }
        Ok(channel)
    }
}

/// Fails with `NotConnected` when the platform has no channel, or no longer. A failure is kept on
/// the channel. Private videos are never read, unlisted ones when `unlisted` says so.
pub async fn read(
    db: &Database,
    connections: &dyn Connections,
    clock: Arc<dyn Clock>,
    platform: Platform,
    unlisted: bool,
) -> CoreResult<ReadingOutcome> {
    let target = db
        .read(move |conn| Target::load(conn, platform, unlisted))
        .await?;
    let target = Arc::new(target);
    match attempt(db, connections, Arc::clone(&clock), &target).await {
        Ok(outcome) => Ok(outcome),
        Err(CoreError::NotTracking) => Err(CoreError::NotTracking),
        Err(error) => Err(settle(db, connections, clock, &target, error).await?),
    }
}

async fn attempt(
    db: &Database,
    connections: &dyn Connections,
    clock: Arc<dyn Clock>,
    target: &Arc<Target>,
) -> CoreResult<ReadingOutcome> {
    let snapshot = collect::collect(connections, clock.as_ref(), target).await?;
    let target = Arc::clone(target);
    db.write(move |tx| record::record(tx, clock.as_ref(), &target, &snapshot))
        .await
}

/// Keeps a failure on the channel, erases it when its time has come, and hands the failure back.
async fn settle(
    db: &Database,
    connections: &dyn Connections,
    clock: Arc<dyn Clock>,
    target: &Arc<Target>,
    error: CoreError,
) -> CoreResult<CoreError> {
    let (platform, member_id) = (target.channel.platform, target.member_id);
    let (failure, target) = (error.to_ipc(), Arc::clone(target));
    let erased = db
        .write(move |tx| {
            let channel = target.current_channel(tx)?;
            if channel.authorized_at != target.channel.authorized_at {
                // The access that failed is no longer the one in use.
                return Ok(false);
            }
            access::note_failure(tx, clock.as_ref(), channel, failure)
        })
        .await?;
    if erased {
        log::info!("the figures of a platform were erased: its access was lost for too long");
        let forgotten = connections.forget(member_id, platform).await;
        db.scrub().await;
        match forgotten {
            Ok(Some(access)) => connections.withdraw(platform, access).await,
            Ok(None) => {}
            Err(error) => log::warn!("an access that no longer works was not forgotten: {error}"),
        }
    }
    Ok(error)
}
