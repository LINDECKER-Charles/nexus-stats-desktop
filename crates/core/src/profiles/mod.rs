//! The profiles followed side by side. Each has a database of its own, so that no query can mix two
//! accounts; this module only knows which ones exist, which one is on screen, and how to open, add
//! and remove them.

pub(crate) mod adoption;
mod changes;
pub(crate) mod files;
mod recovery;
mod roster;

use std::path::Path;
use std::sync::{Arc, PoisonError, RwLock};

use tokio::sync::Mutex;

use crate::account_query::AccountQuery;
use crate::clock::Clock;
use crate::domain::{Account, DailySummary, Settings};
use crate::error::{CoreError, CoreResult};
use crate::nexus::NexusApi;
use crate::service::StatsService;
use crate::storage::{Database, profiles, settings};
use crate::sync::SyncOutcome;
use crate::validation;
use changes::finish_erasures;
use files::DataFiles;
pub use roster::Followed;
use roster::Roster;

/// Every profile costs requests to Nexus Mods at each interval.
pub const MAX_PROFILES: usize = 10;

/// Entry point of the application layer into the domain.
pub struct Profiles {
    app: Database,
    files: DataFiles,
    api: Arc<dyn NexusApi>,
    clock: Arc<dyn Clock>,
    /// Read synchronously by window events and notifications, hence this copy of what is stored.
    settings: RwLock<Settings>,
    roster: Roster,
    /// Held while the list changes, never during a request: one addition or removal at a time.
    changes: Mutex<()>,
    /// Held while a database is opened or closed: a file has one connection, and none once erased.
    opening: Mutex<()>,
}

/// Summary of the day of a profile, to be shown by a notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileDigest {
    pub profile_name: String,
    pub summary: DailySummary,
}

impl Profiles {
    /// Reads the list of profiles, after finishing what an earlier run left halfway. Their databases
    /// are only opened when needed: one that is out of reach delays nothing.
    pub fn open(
        directory: &Path,
        api: Arc<dyn NexusApi>,
        clock: Arc<dyn Clock>,
    ) -> CoreResult<Self> {
        let files = DataFiles::prepare(directory)?;
        let mut app = recovery::open_application(&files)?;
        finish_erasures(&app, &files)?;
        recovery::list_again(&mut app, &files)?;
        adoption::run(&mut app, &files)?;
        let settings = settings::load(&app)?;
        let stored = profiles::list(&app)?;
        let profiles = Self {
            app: Database::new(app),
            files,
            api,
            clock,
            settings: RwLock::new(settings),
            roster: Roster::default(),
            changes: Mutex::default(),
            opening: Mutex::default(),
        };
        for profile in stored {
            profiles.roster.push(Followed {
                account: profile.account,
                active: profile.active,
                service: None,
            });
        }
        Ok(profiles)
    }

    /// Looks up an account from a username or a profile URL, without following it.
    pub async fn find_account(&self, query: &str) -> CoreResult<Account> {
        let found = match AccountQuery::parse(query)? {
            AccountQuery::Name(name) => self.api.account_by_name(&name).await?,
            AccountQuery::MemberId(id) => self.api.account_by_id(id).await?,
        };
        found.ok_or_else(|| CoreError::AccountNotFound(query.trim().to_owned()))
    }

    /// In the order they were added.
    pub fn list(&self) -> Vec<Followed> {
        self.roster.list()
    }

    pub fn members(&self) -> Vec<u32> {
        let followed = self.list();
        followed
            .iter()
            .map(|profile| profile.account.member_id)
            .collect()
    }

    /// Statistics of one profile. Callers name it rather than relying on the active one, so that an
    /// answer or a change never lands under another profile. Fails with `NotTracking` once removed.
    /// Opens its database when it is not, and tries again each time if it is out of reach.
    pub async fn service(&self, member_id: u32) -> CoreResult<Arc<StatsService>> {
        let find = || self.roster.find(member_id).ok_or(CoreError::NotTracking);
        if let Some(service) = find()?.service {
            return Ok(service);
        }
        let _opening = self.opening.lock().await;
        // Opened, or removed, while waiting.
        let profile = find()?;
        if let Some(service) = profile.service {
            return Ok(service);
        }
        let service = self.open_service(profile.account, false).await?;
        self.roster.opened(member_id, &service);
        Ok(service)
    }

    /// Name to put on a notification: `None` when there is nothing to tell apart.
    pub fn distinctive_name(&self, member_id: u32) -> Option<String> {
        self.roster
            .find(member_id)
            .filter(|_| self.list().len() > 1)
            .map(|profile| profile.account.name)
    }

    /// Synchronises a profile, and remembers its name and avatar.
    pub async fn sync(&self, member_id: u32) -> CoreResult<SyncOutcome> {
        let service = self.service(member_id).await?;
        let outcome = service.sync().await?;
        // What was found is recorded: it must be told, whatever happens to the list.
        if let Err(error) = self.remember(&service).await {
            log::warn!("the identity of a profile is left for its next synchronisation: {error}");
        }
        Ok(outcome)
    }

    pub fn settings(&self) -> Settings {
        self.settings
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub async fn update_settings(&self, settings: Settings) -> CoreResult<Settings> {
        validation::settings(&settings)?;
        let saved = settings.clone();
        self.app.write(move |tx| settings::save(tx, &saved)).await?;
        *self
            .settings
            .write()
            .unwrap_or_else(PoisonError::into_inner) = settings.clone();
        Ok(settings)
    }

    /// Summaries that are due now, profile by profile. Each is handed out once.
    pub async fn take_due_digests(&self) -> Vec<ProfileDigest> {
        let settings = self.settings();
        let mut digests = Vec::new();
        for profile in self.list() {
            let digest = match self.service(profile.account.member_id).await {
                Ok(service) => service.take_due_digest(&settings).await,
                Err(error) => Err(error),
            };
            match digest {
                Ok(Some(summary)) => digests.push(ProfileDigest {
                    profile_name: profile.account.name,
                    summary,
                }),
                Ok(None) | Err(CoreError::NotTracking) => {}
                Err(error) => log::warn!("could not prepare a daily digest: {error}"),
            }
        }
        digests
    }

    /// Unless it is new, a missing file is reported rather than replaced by an empty one: it may only
    /// be elsewhere.
    async fn open_service(&self, account: Account, is_new: bool) -> CoreResult<Arc<StatsService>> {
        let database = self.files.profile(account.member_id);
        let (api, clock) = (Arc::clone(&self.api), Arc::clone(&self.clock));
        files::blocking(move || {
            if !is_new && !database.exists() {
                return Err(CoreError::Storage("the file is missing".to_owned()));
            }
            StatsService::open_for(&account, &database, api, clock).map(Arc::new)
        })
        .await
    }

    /// Keeps the name and the avatar last seen on the list.
    async fn remember(&self, service: &StatsService) -> CoreResult<()> {
        let Some(account) = service.account().await? else {
            return Ok(());
        };
        let known = self.roster.find(account.member_id);
        if known.is_none_or(|known| known.account == account) {
            return Ok(());
        }
        let stored = account.clone();
        self.app
            .write(move |tx| profiles::update_account(tx, &stored))
            .await?;
        self.roster.rename(&account);
        Ok(())
    }
}
