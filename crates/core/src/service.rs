use std::path::Path;
use std::sync::Arc;

use jiff::Timestamp;
use jiff::civil::Date;
use rusqlite::{Connection, Transaction};
use tokio::sync::{Mutex, Notify};

use crate::account_query::AccountQuery;
use crate::clock::Clock;
use crate::digest;
use crate::domain::{
    Account, ActivityFilter, ActivityPage, AlertRule, AlertRuleDraft, Analytics, AnalyticsQuery,
    DailySummary, Dashboard, ModDetail, ModOverview, Settings,
};
use crate::error::{CoreError, CoreResult};
use crate::nexus::NexusApi;
use crate::queries;
use crate::storage::activity::ActivityCursor;
use crate::storage::{Database, account, activity, alerts, mods, settings};
use crate::sync::{self, BackfillOutcome, SyncOutcome};
use crate::validation;

const ACTIVITY_PAGE: usize = 30;

/// Single entry point of the application layer into the domain.
pub struct StatsService {
    db: Database,
    api: Arc<dyn NexusApi>,
    clock: Arc<dyn Clock>,
    /// Held for the whole duration of a synchronisation.
    sync_lock: Mutex<()>,
    /// Apart from `sync_lock`: a synchronisation never waits for older statistics.
    backfill_lock: Mutex<()>,
    /// Interrupts the requests made for an account that is no longer tracked.
    tracking_changed: Notify,
}

impl StatsService {
    /// Opens the database, creating or migrating it when needed.
    pub fn open(
        database: &Path,
        api: Arc<dyn NexusApi>,
        clock: Arc<dyn Clock>,
    ) -> CoreResult<Self> {
        Ok(Self {
            db: Database::open(database)?,
            api,
            clock,
            sync_lock: Mutex::default(),
            backfill_lock: Mutex::default(),
            tracking_changed: Notify::new(),
        })
    }

    pub async fn account(&self) -> CoreResult<Option<Account>> {
        self.db
            .read(|conn| Ok(account::find(conn)?.map(|tracking| tracking.account)))
            .await
    }

    /// Looks up an account from a username or a profile URL, without tracking it.
    pub async fn find_account(&self, query: &str) -> CoreResult<Account> {
        let found = match AccountQuery::parse(query)? {
            AccountQuery::Name(name) => self.api.account_by_name(&name).await?,
            AccountQuery::MemberId(id) => self.api.account_by_id(id).await?,
        };
        found.ok_or_else(|| CoreError::AccountNotFound(query.trim().to_owned()))
    }

    /// Replaces the tracked account. Data of a different account is erased; statistics stay empty
    /// until the next `sync`.
    pub async fn track_account(&self, member_id: u32) -> CoreResult<Account> {
        let account = self
            .api
            .account_by_id(member_id)
            .await?
            .ok_or_else(|| CoreError::AccountNotFound(member_id.to_string()))?;
        let tracked = account.clone();
        let replaced = self
            .db
            .write(move |tx| {
                let current = account::find(tx)?.map(|tracking| tracking.account.member_id);
                if current == Some(account.member_id) {
                    account::update_profile(tx, &account)?;
                    return Ok(false);
                }
                account::erase(tx)?;
                account::insert(tx, &account)?;
                alerts::insert_defaults(tx)?;
                Ok(true)
            })
            .await?;
        if replaced {
            self.interrupt_sync().await;
        }
        Ok(tracked)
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

    /// Reads a few older statistics, unless a previous call is still at it. Meant to follow a
    /// synchronisation that the server did not slow down.
    pub async fn backfill(&self) -> CoreResult<BackfillOutcome> {
        let Ok(_running) = self.backfill_lock.try_lock() else {
            return Ok(BackfillOutcome::default());
        };
        let tracking_changed = self.tracking_changed.notified();
        tokio::select! {
            outcome = sync::backfill::run(&self.db, self.api.as_ref()) => outcome,
            () = tracking_changed => Err(CoreError::NotTracking),
        }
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
        self.read_tracked(move |conn| {
            let after = cursor.as_deref().map(ActivityCursor::parse).transpose()?;
            // One more than displayed, to know whether another page follows.
            let mut items = activity::list(conn, filter, after, ACTIVITY_PAGE + 1)?;
            let has_more = items.len() > ACTIVITY_PAGE;
            items.truncate(ACTIVITY_PAGE);
            Ok(ActivityPage {
                next_cursor: items
                    .last()
                    .filter(|_| has_more)
                    .map(|last| ActivityCursor::after(last).encode()),
                unread: activity::count_unread(conn)?,
                items,
            })
        })
        .await
    }

    pub async fn mark_activity_read(&self) -> CoreResult<()> {
        self.write_tracked(|tx| activity::mark_read(tx)).await
    }

    pub async fn alert_rules(&self) -> CoreResult<Vec<AlertRule>> {
        self.read_tracked(alerts::list).await
    }

    /// Creates the rule when `id` is `None`, replaces it otherwise.
    pub async fn save_alert_rule(
        &self,
        id: Option<i64>,
        draft: AlertRuleDraft,
    ) -> CoreResult<AlertRule> {
        validation::alert_trigger(&draft.trigger)?;
        self.write_tracked(move |tx| {
            let reference = match &draft.mod_uid {
                Some(uid) => Some(
                    mods::reference(tx, uid)?.ok_or_else(|| CoreError::ModNotFound(uid.clone()))?,
                ),
                None => None,
            };
            let id = match id {
                Some(id) => {
                    alerts::replace(tx, id, &draft)?;
                    id
                }
                None => alerts::insert(tx, &draft)?,
            };
            Ok(AlertRule {
                id,
                reference,
                trigger: draft.trigger,
                enabled: draft.enabled,
            })
        })
        .await
    }

    pub async fn delete_alert_rule(&self, id: i64) -> CoreResult<()> {
        self.write_tracked(move |tx| alerts::delete(tx, id)).await
    }

    pub async fn settings(&self) -> CoreResult<Settings> {
        self.db.read(settings::load).await
    }

    pub async fn update_settings(&self, settings: Settings) -> CoreResult<Settings> {
        validation::settings(&settings)?;
        let save = move |tx: &Transaction<'_>| settings::save(tx, &settings).map(|()| settings);
        self.db.write(save).await
    }

    /// Hands out the summary of today once its time has passed or, before that, the one of yesterday
    /// if the computer was off at that time. Each day is handed out once.
    pub async fn take_due_digest(&self) -> CoreResult<Option<DailySummary>> {
        let clock = Arc::clone(&self.clock);
        let take = move |tx: &Transaction<'_>| digest::take_due(tx, clock.as_ref());
        self.db.write(take).await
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

    async fn read_tracked<T, F>(&self, query: F) -> CoreResult<T>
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
