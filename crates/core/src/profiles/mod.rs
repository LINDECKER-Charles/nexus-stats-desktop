//! The profiles followed side by side. Each has a database of its own, so that no query can mix two
//! accounts; this module only knows which ones exist, which one is on screen, and how to open, add
//! and remove them.

pub(crate) mod adoption;
mod changes;
pub(crate) mod files;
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
use crate::storage::{self, Database, Schema, profiles, settings};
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
    /// Held while the list changes: one addition or removal at a time.
    changes: Mutex<()>,
}

/// Summary of the day of a profile, to be shown by a notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileDigest {
    pub profile_name: String,
    pub summary: DailySummary,
}

impl Profiles {
    /// Opens every profile. Finishes first what an earlier run left halfway.
    pub fn open(
        directory: &Path,
        api: Arc<dyn NexusApi>,
        clock: Arc<dyn Clock>,
    ) -> CoreResult<Self> {
        let files = DataFiles::prepare(directory)?;
        let mut app = storage::connect(&files.application(), Schema::Application)?;
        adoption::run(&mut app, &files)?;
        finish_erasures(&app, &files)?;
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
        };
        for profile in stored {
            let service = profiles.open_existing(profile.account.member_id);
            if let Err(error) = &service {
                log::error!("the database of a profile could not be opened: {error}");
            }
            profiles
                .roster
                .push(Followed::new(profile.account, profile.active, service));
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
    pub fn service(&self, member_id: u32) -> CoreResult<Arc<StatsService>> {
        self.roster
            .find(member_id)
            .ok_or(CoreError::NotTracking)?
            .service()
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
        let service = self.service(member_id)?;
        let outcome = service.sync().await?;
        if let Some(account) = service.account().await?
            && self
                .roster
                .find(member_id)
                .is_some_and(|known| known.account != account)
        {
            self.remember(account).await?;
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
            let Ok(service) = profile.service() else {
                continue;
            };
            match service.take_due_digest(&settings).await {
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

    /// A missing file is reported rather than replaced by an empty one: it may only be elsewhere.
    fn open_existing(&self, member_id: u32) -> CoreResult<Arc<StatsService>> {
        if self.files.profile(member_id).exists() {
            self.open_service(member_id)
        } else {
            Err(CoreError::Storage("the file is missing".to_owned()))
        }
    }

    fn open_service(&self, member_id: u32) -> CoreResult<Arc<StatsService>> {
        let database = self.files.profile(member_id);
        StatsService::open(&database, Arc::clone(&self.api), Arc::clone(&self.clock)).map(Arc::new)
    }

    async fn remember(&self, account: Account) -> CoreResult<()> {
        let stored = account.clone();
        self.app
            .write(move |tx| profiles::update_account(tx, &stored))
            .await?;
        self.roster.rename(&account);
        Ok(())
    }
}
