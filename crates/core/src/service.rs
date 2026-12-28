mod alerts;
mod posts;
pub(crate) mod replica;
mod tracking_sync;
mod video_sync;
mod videos;

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use jiff::Timestamp;
use jiff::civil::Date;
use rusqlite::{Connection, Transaction};
use tokio::sync::{Mutex, Notify};

use crate::clock::Clock;
use crate::digest;
use crate::domain::{
    Account, ActivityFilter, ActivityPage, Analytics, AnalyticsQuery, DailySummary, Dashboard,
    ModDetail, ModOverview, Settings,
};
use crate::error::{CoreError, CoreResult};
use crate::nexus::NexusApi;
use crate::queries;
use crate::storage::{self, Database, Schema, account, activity};
use crate::sync::{self, BackfillOutcome, SyncOutcome};

/// Everything about one account, in a database of its own. It knows nothing of the other profiles:
/// see `Profiles`.
pub struct StatsService {
    db: Database,
    api: Arc<dyn NexusApi>,
    clock: Arc<dyn Clock>,
    /// Held for the whole duration of a synchronisation.
    sync_lock: Mutex<()>,
    /// Apart from `sync_lock`: a synchronisation never waits for older statistics.
    backfill_lock: Mutex<()>,
    /// Same, for the videos: a synchronisation never waits for another platform.
    reading_lock: Mutex<()>,
    /// Interrupts the requests made for an account that is no longer tracked.
    tracking_changed: Notify,
    /// Changes when another process writes to the database, see `changed_elsewhere`.
    seen_version: AtomicI64,
}

/// `SQLite` counts from 1.
const UNSEEN: i64 = 0;

impl StatsService {
    /// Opens the database, creating or migrating it when needed.
    pub fn open(
        database: &Path,
        api: Arc<dyn NexusApi>,
        clock: Arc<dyn Clock>,
    ) -> CoreResult<Self> {
        let conn = storage::connect(database, Schema::Profile)?;
        Ok(Self::on(conn, api, clock))
    }

    /// Opens the database of a known account, which is put back when it is missing: a power cut may
    /// undo the last changes.
    pub fn open_for(
        account: &Account,
        database: &Path,
        api: Arc<dyn NexusApi>,
        clock: Arc<dyn Clock>,
    ) -> CoreResult<Self> {
        let mut conn = storage::connect(database, Schema::Profile)?;
        if account::find(&conn)?.is_none() {
            let tx = conn.transaction()?;
            start_tracking(&tx, account)?;
            tx.commit()?;
        }
        Ok(Self::on(conn, api, clock))
    }

    /// Opens the database of a running application, from another process.
    pub(crate) fn join(
        database: &Path,
        api: Arc<dyn NexusApi>,
        clock: Arc<dyn Clock>,
    ) -> CoreResult<Self> {
        let conn = storage::join(database, Schema::Profile)?;
        Ok(Self::on(conn, api, clock))
    }

    fn on(conn: Connection, api: Arc<dyn NexusApi>, clock: Arc<dyn Clock>) -> Self {
        Self {
            db: Database::new(conn),
            api,
            clock,
            sync_lock: Mutex::default(),
            backfill_lock: Mutex::default(),
            reading_lock: Mutex::default(),
            tracking_changed: Notify::new(),
            seen_version: AtomicI64::new(UNSEEN),
        }
    }

    pub async fn account(&self) -> CoreResult<Option<Account>> {
        self.db
            .read(|conn| Ok(account::find(conn)?.map(|tracking| tracking.account)))
            .await
    }

    /// Replaces the tracked account. Data of a different account is erased; statistics stay empty
    /// until the next `sync`.
    pub async fn track(&self, account: Account) -> CoreResult<()> {
        let replaced = self
            .db
            .write(move |tx| {
                let current = account::find(tx)?.map(|tracking| tracking.account.member_id);
                if current == Some(account.member_id) {
                    account::update_profile(tx, &account)?;
                    return Ok(false);
                }
                account::erase(tx)?;
                start_tracking(tx, &account)?;
                Ok(true)
            })
            .await?;
        if replaced {
            self.interrupt_sync().await;
        }
        Ok(())
    }

    /// Erases the account and everything derived from it. Settings are kept.
    pub async fn untrack_account(&self) -> CoreResult<()> {
        self.db.write(|tx| account::erase(tx)).await?;
        self.interrupt_sync().await;
        Ok(())
    }

    /// Fetches the counters, records what changed and evaluates the alert rules.
    /// Fails with `SyncInProgress` when another synchronisation is running.
    pub async fn sync(&self) -> CoreResult<SyncOutcome> {
        let _running = self
            .sync_lock
            .try_lock()
            .map_err(|_| CoreError::SyncInProgress)?;
        // Listens before the account is read, so no change can slip in between.
        let tracking_changed = self.tracking_changed.notified();
        tokio::select! {
            outcome = sync::run(&self.db, self.api.as_ref(), Arc::clone(&self.clock)) => outcome,
            () = tracking_changed => Err(CoreError::NotTracking),
        }
    }

    /// Reads a few older statistics, in `budget` requests at most, unless a previous call is still
    /// at it. Meant to follow a synchronisation that the server did not slow down.
    pub async fn backfill(&self, budget: u32) -> CoreResult<BackfillOutcome> {
        let Ok(_running) = self.backfill_lock.try_lock() else {
            return Ok(BackfillOutcome::default());
        };
        let tracking_changed = self.tracking_changed.notified();
        tokio::select! {
            outcome = sync::backfill::run(&self.db, self.api.as_ref(), budget) => outcome,
            () = tracking_changed => Err(CoreError::NotTracking),
        }
    }

    /// Whether another process, an agent, wrote to the database since the last call.
    pub async fn changed_elsewhere(&self) -> CoreResult<bool> {
        let version = self
            .db
            .read(|conn| Ok(conn.pragma_query_value(None, "data_version", |row| row.get(0))?))
            .await?;
        let seen = self.seen_version.swap(version, Ordering::Relaxed);
        Ok(seen != UNSEEN && seen != version)
    }

    pub async fn last_sync_at(&self) -> CoreResult<Option<Timestamp>> {
        self.db
            .read(|conn| Ok(account::find(conn)?.and_then(|tracking| tracking.last_sync_at)))
            .await
    }

    pub async fn dashboard(&self) -> CoreResult<Dashboard> {
        self.view(queries::dashboard::load).await
    }

    pub async fn analytics(&self, query: AnalyticsQuery) -> CoreResult<Analytics> {
        self.view(move |conn, clock| queries::analytics::load(conn, clock, &query))
            .await
    }

    pub async fn daily_summary(&self, day: Date) -> CoreResult<DailySummary> {
        self.view(move |conn, clock| queries::summary::of_day(conn, clock, day))
            .await
    }

    pub async fn mods(&self) -> CoreResult<Vec<ModOverview>> {
        self.view(queries::mods::list).await
    }

    pub async fn mod_detail(&self, uid: &str) -> CoreResult<ModDetail> {
        let uid = uid.to_owned();
        self.view(move |conn, clock| queries::mods::detail(conn, clock, &uid))
            .await
    }

    pub async fn activity(
        &self,
        filter: ActivityFilter,
        cursor: Option<String>,
    ) -> CoreResult<ActivityPage> {
        self.read_tracked(move |conn| queries::activity::page(conn, filter, cursor.as_deref()))
            .await
    }

    pub async fn unread_activity(&self) -> CoreResult<u32> {
        self.read_tracked(activity::count_unread).await
    }

    pub async fn mark_activity_read(&self) -> CoreResult<()> {
        self.write_tracked(|tx| activity::mark_read(tx)).await
    }

    /// Hands out the summary of today once its time has passed or, before that, the one of yesterday
    /// if the computer was off at that time. Each day is handed out once.
    pub async fn take_due_digest(&self, settings: &Settings) -> CoreResult<Option<DailySummary>> {
        let clock = Arc::clone(&self.clock);
        let settings = settings.clone();
        let take = move |tx: &Transaction<'_>| digest::take_due(tx, clock.as_ref(), &settings);
        self.db.write(take).await
    }

    /// Interrupts what is running and releases the file. Every later call fails with `NotTracking`.
    pub async fn close(&self) {
        // Closed first: nothing can start again while the former requests are let go.
        self.db.close().await;
        self.interrupt_sync().await;
        drop(self.backfill_lock.lock().await);
        drop(self.reading_lock.lock().await);
    }

    /// Leaves the check made by the final transaction as the only protection.
    #[cfg(test)]
    pub(crate) async fn uninterruptible_sync(&self) -> CoreResult<SyncOutcome> {
        sync::run(&self.db, self.api.as_ref(), Arc::clone(&self.clock)).await
    }

    /// Wakes the running synchronisation up and waits until it has let go, so that the caller can
    /// start the next one right away.
    async fn interrupt_sync(&self) {
        self.tracking_changed.notify_waiters();
        drop(self.sync_lock.lock().await);
    }

    /// Reads what depends on the local calendar.
    async fn view<T, F>(&self, query: F) -> CoreResult<T>
    where
        T: Send + 'static,
        F: FnOnce(&Connection, &dyn Clock) -> CoreResult<T> + Send + 'static,
    {
        let clock = Arc::clone(&self.clock);
        self.read_tracked(move |conn| query(conn, clock.as_ref()))
            .await
    }

    pub(crate) async fn read_tracked<T, F>(&self, query: F) -> CoreResult<T>
    where
        T: Send + 'static,
        F: FnOnce(&Connection) -> CoreResult<T> + Send + 'static,
    {
        self.db
            .read(|conn| {
                account::require(conn)?;
                query(conn)
            })
            .await
    }

    async fn write_tracked<T, F>(&self, change: F) -> CoreResult<T>
    where
        T: Send + 'static,
        F: FnOnce(&Transaction<'_>) -> CoreResult<T> + Send + 'static,
    {
        self.db
            .write(|tx| {
                account::require(tx)?;
                change(tx)
            })
            .await
    }
}

fn start_tracking(tx: &Transaction<'_>, account: &Account) -> CoreResult<()> {
    account::insert(tx, account)?;
    storage::alerts::insert_defaults(tx)
}
