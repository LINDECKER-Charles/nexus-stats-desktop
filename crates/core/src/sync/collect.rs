use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use futures_util::{StreamExt, stream};
use jiff::Timestamp;

use crate::domain::Account;
use crate::error::{CoreError, CoreResult};
use crate::nexus::{EndorsementBatch, MonthlyPage, NexusApi, RemoteMod};
use crate::storage::endorsements::Coverage;
use crate::storage::mods::StoredMod;

const CONCURRENT_FETCHES: usize = 4;

/// Everything one synchronisation read from Nexus Mods.
pub struct Snapshot {
    pub account: Account,
    pub mods: Vec<RemoteMod>,
    /// The latest months. `None` when the request failed: the stored ones are kept.
    pub monthly: Option<MonthlyPage>,
    /// By mod, for those whose endorsements were due and could be fetched.
    pub endorsements: HashMap<String, FetchedEndorsements>,
    /// The server refused some of the optional requests above, to be slowed down.
    pub rate_limited: bool,
    /// Longest delay it asked for, when it did.
    pub retry_after_secs: Option<u64>,
}

pub struct FetchedEndorsements {
    pub batch: EndorsementBatch,
    /// `None` when the fetch resumed from a cursor, which leaves the coverage as it was.
    pub coverage: Option<Coverage>,
}

pub async fn collect(
    api: &dyn NexusApi,
    member_id: u32,
    known: &HashMap<String, StoredMod>,
    backfill_from: Timestamp,
) -> CoreResult<Snapshot> {
    let main = async { tokio::try_join!(api.account_by_id(member_id), api.mods_of(member_id)) };
    let (main, monthly) = tokio::join!(main, api.monthly_downloads(member_id, 1));
    let (account, mods) = main?;
    let account = account.ok_or_else(|| CoreError::AccountNotFound(member_id.to_string()))?;
    if mods.is_empty() && !known.is_empty() && account.public_mod_count > 0 {
        return Err(CoreError::NexusUnavailable(
            "the list of mods is empty although the account has public mods".to_owned(),
        ));
    }
    let limit = RateLimit::default();
    let monthly = monthly
        .inspect_err(|error| {
            limit.observe(error);
            log::warn!("could not refresh the monthly downloads: {error}");
        })
        .ok();
    let endorsements = fetch_endorsements(api, plan(&mods, known, backfill_from), &limit).await;
    Ok(Snapshot {
        account,
        mods,
        monthly,
        endorsements,
        rate_limited: limit.is_reached(),
        retry_after_secs: limit.retry_after_secs(),
    })
}

/// Shared by concurrent requests, so that the first refusal stops the following ones.
#[derive(Default)]
struct RateLimit {
    reached: AtomicBool,
    retry_after_secs: AtomicU64,
}

impl RateLimit {
    fn observe(&self, error: &CoreError) {
        if let CoreError::RateLimited { retry_after_secs } = error {
            self.reached.store(true, Ordering::Relaxed);
            self.retry_after_secs
                .fetch_max(retry_after_secs.unwrap_or(0), Ordering::Relaxed);
        }
    }

    fn is_reached(&self) -> bool {
        self.reached.load(Ordering::Relaxed)
    }

    fn retry_after_secs(&self) -> Option<u64> {
        Some(self.retry_after_secs.load(Ordering::Relaxed)).filter(|delay| *delay > 0)
    }
}

struct Fetch {
    mod_uid: String,
    from: FetchFrom,
}

enum FetchFrom {
    Cursor(String),
    Instant(Timestamp),
}

/// Mods whose endorsement counter moved since their endorsements were last fetched.
fn plan(
    mods: &[RemoteMod],
    known: &HashMap<String, StoredMod>,
    backfill_from: Timestamp,
) -> Vec<Fetch> {
    mods.iter()
        .filter_map(|remote| {
            let sync = known
                .get(&remote.uid)
                .map(|stored| &stored.endorsement_sync);
            let synced_count = sync.and_then(|sync| sync.synced_count).unwrap_or(0);
            if synced_count == remote.endorsements {
                return None;
            }
            let cursor = sync.and_then(|sync| sync.cursor.clone());
            Some(Fetch {
                mod_uid: remote.uid.clone(),
                from: cursor.map_or(FetchFrom::Instant(backfill_from), FetchFrom::Cursor),
            })
        })
        .collect()
}

/// A mod that fails is left out and will be due again next time.
async fn fetch_endorsements(
    api: &dyn NexusApi,
    fetches: Vec<Fetch>,
    limit: &RateLimit,
) -> HashMap<String, FetchedEndorsements> {
    let mut by_mod = HashMap::new();
    let mut results = stream::iter(fetches)
        .map(|fetch| fetch_one(api, fetch, limit))
        .buffer_unordered(CONCURRENT_FETCHES);
    while let Some(result) = results.next().await {
        by_mod.extend(result);
    }
    by_mod
}

async fn fetch_one(
    api: &dyn NexusApi,
    fetch: Fetch,
    limit: &RateLimit,
) -> Option<(String, FetchedEndorsements)> {
    if limit.is_reached() {
        return None;
    }
    match request(api, &fetch).await {
        Ok(endorsements) => Some((fetch.mod_uid, endorsements)),
        Err(error) => {
            limit.observe(&error);
            // The log is meant to be attached to public issues: it does not say which mod.
            log::warn!("could not fetch the endorsements of a mod: {error}");
            None
        }
    }
}

async fn request(api: &dyn NexusApi, fetch: &Fetch) -> CoreResult<FetchedEndorsements> {
    match &fetch.from {
        FetchFrom::Cursor(cursor) => Ok(FetchedEndorsements {
            batch: api.endorsements_after(&fetch.mod_uid, cursor).await?,
            coverage: None,
        }),
        FetchFrom::Instant(since) => {
            let batch = api.latest_endorsements(&fetch.mod_uid, *since).await?;
            let coverage = if batch.truncated {
                Coverage::From {
                    instant: *since,
                    history_cursor: batch.history_cursor.clone(),
                }
            } else {
                Coverage::Everything
            };
            Ok(FetchedEndorsements {
                batch,
                coverage: Some(coverage),
            })
        }
    }
}
