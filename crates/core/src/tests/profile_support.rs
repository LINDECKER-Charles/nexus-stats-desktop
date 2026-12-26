use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use tempfile::TempDir;

use super::support::{AUTHOR, FakeNexusApi, FixedClock, OTHER_AUTHOR, account};
use crate::domain::SyncStatus;
use crate::error::CoreResult;
use crate::profiles::Profiles;
use crate::profiles::files::DataFiles;
use crate::scheduling::{SyncCoordinator, SyncObserver};
use crate::sync::Notice;

pub const NOW: &str = "2026-03-10T12:00:00Z";

/// A data folder that outlives the application: closing and opening it again is a restart.
pub struct Installation {
    pub api: Arc<FakeNexusApi>,
    pub clock: Arc<FixedClock>,
    directory: TempDir,
}

impl Installation {
    pub fn new(now: &str) -> Self {
        let api = Arc::new(FakeNexusApi::default());
        api.remote().accounts = [(AUTHOR, "Some Author"), (OTHER_AUTHOR, "Other Author")]
            .map(|(member_id, name)| (member_id, account(member_id, name)))
            .into();
        Self {
            api,
            clock: Arc::new(FixedClock::new(now, "UTC0")),
            directory: tempfile::tempdir().unwrap(),
        }
    }

    pub fn try_open(&self) -> CoreResult<Profiles> {
        Profiles::open(self.directory.path(), self.api.clone(), self.clock.clone())
    }

    pub fn open(&self) -> Profiles {
        self.try_open().unwrap()
    }

    /// Two profiles that own one mod each: `a` for the first, `b` for the second, on screen.
    pub async fn with_two_profiles(&self) -> Profiles {
        {
            let mut remote = self.api.remote();
            remote.add_mod_of(AUTHOR, "a", 100);
            remote.add_mod_of(OTHER_AUTHOR, "b", 5_000);
        }
        let profiles = self.open();
        for member_id in [AUTHOR, OTHER_AUTHOR] {
            profiles.add(member_id).await.unwrap();
        }
        profiles
    }

    pub fn path(&self) -> &Path {
        self.directory.path()
    }

    /// That many accounts followed, numbered from 1, with a mod each: `m1` for the first.
    pub async fn with_authors(&self, count: u32) -> Profiles {
        let profiles = self.open();
        for id in 1..=count {
            {
                let mut remote = self.api.remote();
                let author = account(id, &format!("Author {id}"));
                remote.accounts.insert(id, author);
                remote.add_mod_of(id, &format!("m{id}"), 10);
            }
            profiles.add(id).await.unwrap();
        }
        profiles
    }

    pub fn files(&self) -> DataFiles {
        DataFiles::prepare(self.directory.path()).unwrap()
    }

    /// Everything stored, by relative path.
    pub fn stored(&self) -> Vec<String> {
        let mut found = Vec::new();
        let mut folders: Vec<PathBuf> = vec![self.directory.path().to_owned()];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path);
                } else {
                    let relative = path.strip_prefix(self.directory.path()).unwrap();
                    found.push(relative.to_string_lossy().replace('\\', "/"));
                }
            }
        }
        found.sort();
        found
    }
}

/// Active profile first, then the others in their order.
pub fn active(profiles: &Profiles) -> Option<u32> {
    let shown: Vec<u32> = profiles
        .list()
        .iter()
        .filter(|profile| profile.active)
        .map(|profile| profile.account.member_id)
        .collect();
    assert!(shown.len() <= 1, "at most one profile is on screen");
    shown.first().copied()
}

#[derive(Debug, Clone, PartialEq)]
pub enum Told {
    Status(u32, SyncStatus),
    Data(u32),
    Found(u32, usize),
}

/// Remembers what the interface and the user would have been told.
#[derive(Default)]
pub struct Witness(Mutex<Vec<Told>>);

impl Witness {
    pub fn take(&self) -> Vec<Told> {
        std::mem::take(&mut self.0.lock().unwrap())
    }
}

impl SyncObserver for Witness {
    fn status_changed(&self, member_id: u32, status: SyncStatus) {
        self.0.lock().unwrap().push(Told::Status(member_id, status));
    }

    fn data_changed(&self, member_id: u32) {
        self.0.lock().unwrap().push(Told::Data(member_id));
    }

    fn found(&self, member_id: u32, notices: &[Notice]) {
        let mut told = self.0.lock().unwrap();
        told.push(Told::Found(member_id, notices.len()));
    }
}

pub struct Running {
    pub profiles: Arc<Profiles>,
    pub coordinator: Arc<SyncCoordinator>,
    pub witness: Arc<Witness>,
}

impl Running {
    pub async fn start(installation: &Installation, profiles: Profiles) -> Self {
        let profiles = Arc::new(profiles);
        let witness = Arc::new(Witness::default());
        let coordinator = SyncCoordinator::new(
            Arc::clone(&profiles),
            installation.clock.clone(),
            witness.clone(),
        );
        Self {
            coordinator: Arc::new(coordinator.await),
            profiles,
            witness,
        }
    }
}
