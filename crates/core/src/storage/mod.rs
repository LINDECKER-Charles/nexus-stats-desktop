//! `SQLite` persistence. Functions of the submodules take a connection so callers decide what
//! belongs to one transaction.

use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use rusqlite::{Connection, ErrorCode, OpenFlags, Transaction, TransactionBehavior};

use crate::error::{CoreError, CoreResult};

pub mod account;
pub mod account_stats;
pub mod activity;
pub mod alerts;
pub mod channels;
pub mod convert;
pub mod endorsement_history;
pub mod endorsements;
pub mod migrations;
pub mod mods;
pub mod monthly;
pub mod posts;
pub mod profiles;
pub mod settings;
pub mod stats;
pub mod video_stats;
pub mod videos;

const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// Opening a profile gives up sooner: ten that are locked must not keep the window from showing up.
/// It is tried again whenever the profile is needed.
pub const OPENING_TIMEOUT: Duration = Duration::from_millis(100);

/// What a database holds, and how much a crash may cost it.
#[derive(Debug, Clone, Copy)]
pub enum Schema {
    /// Statistics of one profile. The next synchronisation reads again what a power cut undid.
    Profile,
    /// Settings and list of profiles. Files are moved and deleted on its word: a commit must be on
    /// the disk before the caller goes on.
    Application,
}

pub fn connect(path: &Path, schema: Schema) -> CoreResult<Connection> {
    let (migrations, synchronous, patience) = match schema {
        Schema::Profile => (migrations::PROFILE, "NORMAL", OPENING_TIMEOUT),
        Schema::Application => (migrations::APPLICATION, "FULL", BUSY_TIMEOUT),
    };
    let mut conn = Connection::open(path)?;
    conn.busy_timeout(patience)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", synchronous)?;
    configure(&conn)?;
    migrations::apply(&mut conn, migrations)?;
    conn.busy_timeout(BUSY_TIMEOUT)?;
    Ok(conn)
}

/// Opens a database that belongs to another process: nothing is created nor migrated.
pub fn join(path: &Path, schema: Schema) -> CoreResult<Connection> {
    let expected = match schema {
        Schema::Profile => migrations::PROFILE,
        Schema::Application => migrations::APPLICATION,
    };
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let conn = Connection::open_with_flags(path, flags)?;
    conn.busy_timeout(BUSY_TIMEOUT)?;
    configure(&conn)?;
    if migrations::version(&conn)? != expected.len() {
        return Err(CoreError::Storage(
            "start this version of the application once, then try again".to_owned(),
        ));
    }
    Ok(conn)
}

/// What is not kept in the file itself.
fn configure(conn: &Connection) -> CoreResult<()> {
    conn.pragma_update(None, "foreign_keys", true)?;
    // Otherwise, what is erased stays readable in the file until something takes its place.
    conn.pragma_update(None, "secure_delete", true)?;
    Ok(())
}

/// One connection, used from the blocking thread pool so queries never stall the async runtime.
#[derive(Clone)]
pub struct Database {
    /// `None` once closed.
    conn: Arc<Mutex<Option<Connection>>>,
}

impl Database {
    pub fn new(conn: Connection) -> Self {
        Self {
            conn: Arc::new(Mutex::new(Some(conn))),
        }
    }

    /// Lets the query in progress finish, then releases the file: Windows does not delete one that
    /// is open. Every later call fails with `NotTracking`.
    pub async fn close(&self) {
        let conn = Arc::clone(&self.conn);
        let close = move || drop(conn.lock().unwrap_or_else(PoisonError::into_inner).take());
        if let Err(error) = tokio::task::spawn_blocking(close).await {
            log::warn!("a database was not closed: {error}");
        }
    }

    pub async fn read<T, F>(&self, query: F) -> CoreResult<T>
    where
        T: Send + 'static,
        F: FnOnce(&Connection) -> CoreResult<T> + Send + 'static,
    {
        self.run(move |conn| query(conn)).await
    }

    /// Commits when `change` succeeds, leaves the database untouched otherwise.
    pub async fn write<T, F>(&self, change: F) -> CoreResult<T>
    where
        T: Send + 'static,
        F: FnOnce(&Transaction<'_>) -> CoreResult<T> + Send + 'static,
    {
        self.run(move |conn| {
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let value = change(&tx)?;
            tx.commit()?;
            Ok(value)
        })
        .await
    }

    /// Empties the write-ahead log, where what was just erased can still be read. Best effort:
    /// another process may be reading it.
    pub async fn scrub(&self) {
        let is_busy = self.run(|conn| {
            let checkpoint = "PRAGMA wal_checkpoint(TRUNCATE)";
            Ok(conn.query_row(checkpoint, [], |row| row.get::<_, bool>(0))?)
        });
        // One that is prevented is not an error for SQLite.
        if is_busy.await.unwrap_or(true) {
            log::warn!("what was erased may still be in the log of a database");
        }
    }

    async fn run<T, F>(&self, work: F) -> CoreResult<T>
    where
        T: Send + 'static,
        F: FnOnce(&mut Connection) -> CoreResult<T> + Send + 'static,
    {
        let conn = Arc::clone(&self.conn);
        tokio::task::spawn_blocking(move || {
            // A panic rolls its transaction back, so the connection stays usable.
            let mut conn = conn.lock().unwrap_or_else(PoisonError::into_inner);
            work(conn.as_mut().ok_or(CoreError::NotTracking)?)
        })
        .await
        .map_err(|error| CoreError::Internal(format!("database task failed: {error}")))?
    }
}

impl From<rusqlite::Error> for CoreError {
    fn from(error: rusqlite::Error) -> Self {
        match error.sqlite_error_code() {
            Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => {
                Self::Damaged(error.to_string())
            }
            _ => Self::Storage(error.to_string()),
        }
    }
}
