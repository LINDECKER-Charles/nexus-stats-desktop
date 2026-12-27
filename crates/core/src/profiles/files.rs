//! Where everything is stored, and how files are moved and erased.

use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fs, thread};

use crate::error::{CoreError, CoreResult};

const APPLICATION: &str = "app.db";
const PROFILES: &str = "profiles";
/// Single database of the versions that followed one account only.
const FORMER: &str = "nexus-stats.db";

/// What `SQLite` keeps beside a database, erased before it: a database without them can still be
/// told from one that was never there.
const COMPANIONS: [&str; 3] = ["-wal", "-shm", "-journal"];

/// Antivirus and indexing software open new files for an instant.
const ATTEMPTS: u32 = 5;
const PAUSE: Duration = Duration::from_millis(40);

#[derive(Debug, Clone)]
pub struct DataFiles {
    directory: PathBuf,
}

impl DataFiles {
    /// Creates the folders that are missing.
    pub fn prepare(directory: &Path) -> CoreResult<Self> {
        fs::create_dir_all(directory.join(PROFILES))?;
        Ok(Self {
            directory: directory.to_owned(),
        })
    }

    /// Leaves the folders as they are.
    pub fn existing(directory: &Path) -> Self {
        Self {
            directory: directory.to_owned(),
        }
    }

    pub fn application(&self) -> PathBuf {
        self.directory.join(APPLICATION)
    }

    pub fn former(&self) -> PathBuf {
        self.directory.join(FORMER)
    }

    pub fn profile(&self, member_id: u32) -> PathBuf {
        self.directory
            .join(PROFILES)
            .join(format!("{member_id}.db"))
    }

    /// Members whose database is there.
    pub fn stored_profiles(&self) -> CoreResult<Vec<u32>> {
        let mut members = Vec::new();
        for entry in fs::read_dir(self.directory.join(PROFILES))? {
            let path = entry?.path();
            let is_database = path.extension().is_some_and(|extension| extension == "db");
            let name = path.file_stem().and_then(|stem| stem.to_str());
            if let Some(member_id) = name.filter(|_| is_database).and_then(|id| id.parse().ok()) {
                members.push(member_id);
            }
        }
        members.sort_unstable();
        Ok(members)
    }
}

/// Renames a database that cannot be read, with what goes with it, and tells its new place.
pub fn set_aside(database: &Path) -> CoreResult<PathBuf> {
    let mut index = 1;
    let mut aside = database.with_extension("damaged-1.db");
    while aside.exists() {
        index += 1;
        aside = database.with_extension(format!("damaged-{index}.db"));
    }
    // First what `SQLite` would read with the database that takes this place.
    for companion in COMPANIONS {
        let from = beside(database, companion);
        if from.exists() {
            patiently(|| fs::rename(&from, beside(&aside, companion)))?;
        }
    }
    patiently(|| fs::rename(database, &aside))?;
    Ok(aside)
}

/// Moves a closed database. Refuses to replace another one.
pub fn relocate(from: &Path, to: &Path) -> CoreResult<()> {
    if to.exists() {
        return Err(CoreError::Storage(
            "a database is already there: nothing was replaced".to_owned(),
        ));
    }
    Ok(patiently(|| fs::rename(from, to))?)
}

/// Deletes a database and what goes with it. Succeeds when there is nothing to delete.
pub fn erase(database: &Path) -> CoreResult<()> {
    for companion in COMPANIONS {
        delete(&beside(database, companion))?;
    }
    Ok(delete(database)?)
}

fn beside(database: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(database);
    name.push(suffix);
    PathBuf::from(name)
}

fn delete(path: &Path) -> io::Result<()> {
    patiently(|| match fs::remove_file(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        outcome => outcome,
    })
}

fn patiently(operation: impl Fn() -> io::Result<()>) -> io::Result<()> {
    for _ in 1..ATTEMPTS {
        if operation().is_ok() {
            return Ok(());
        }
        thread::sleep(PAUSE);
    }
    operation()
}

impl From<io::Error> for CoreError {
    fn from(error: io::Error) -> Self {
        Self::Storage(error.to_string())
    }
}

/// Runs what waits for the disk away from the async runtime.
pub async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> CoreResult<T> + Send + 'static,
) -> CoreResult<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| CoreError::Internal(format!("file task failed: {error}")))?
}
