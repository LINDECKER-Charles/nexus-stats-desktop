//! Finds the list of profiles again when the database of the application was lost or damaged: each
//! profile keeps its own identity, and its history cannot be downloaded a second time.

use std::path::Path;

use rusqlite::{Connection, TransactionBehavior};

use super::files::{self, DataFiles};
use crate::error::{CoreError, CoreResult};
use crate::storage::account::Tracking;
use crate::storage::{self, OPENING_TIMEOUT, Schema, account, migrations, profiles, settings};

/// Opens the database of the application. A damaged one is put aside, never deleted, and replaced.
pub fn open_application(files: &DataFiles) -> CoreResult<Connection> {
    let database = files.application();
    match open_readable(&database) {
        Err(CoreError::Damaged(error)) => {
            let aside = files::set_aside(&database)?;
            log::error!(
                "the database of the application is damaged and was renamed {}: {error}",
                aside.display()
            );
            open_readable(&database)
        }
        outcome => outcome,
    }
}

/// Damage may only show once the tables are read.
fn open_readable(database: &Path) -> CoreResult<Connection> {
    let conn = storage::connect(database, Schema::Application)?;
    settings::find(&conn)?;
    profiles::list(&conn)?;
    profiles::erasures(&conn)?;
    Ok(conn)
}

/// Puts back on the list the profiles whose file is there, unless it is waiting to be erased.
pub fn list_again(app: &mut Connection, files: &DataFiles) -> CoreResult<()> {
    let listed = profiles::list(app)?;
    let mut known = profiles::erasures(app)?;
    known.extend(listed.iter().map(|profile| profile.account.member_id));
    let mut found = Vec::new();
    for member_id in files.stored_profiles()? {
        if known.contains(&member_id) {
            continue;
        }
        match identify(&files.profile(member_id)) {
            Ok(Some(tracking)) if tracking.account.member_id == member_id => found.push(tracking),
            Ok(_) => log::warn!("the file of an unlisted profile names no account"),
            Err(error) => log::warn!("an unlisted profile could not be read: {error}"),
        }
    }
    if found.is_empty() {
        return Ok(());
    }
    // The order they were added in is lost: this is the closest to it.
    found.sort_by_key(|tracking| (tracking.first_sync_at.is_none(), tracking.first_sync_at));
    let tx = app.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for tracking in &found {
        profiles::register(&tx, &tracking.account)?;
    }
    profiles::show_one(&tx)?;
    tx.commit()?;
    log::warn!("{} unlisted profiles were found again", found.len());
    Ok(())
}

fn identify(database: &Path) -> CoreResult<Option<Tracking>> {
    let conn = Connection::open(database)?;
    conn.busy_timeout(OPENING_TIMEOUT)?;
    if migrations::version(&conn)? == 0 {
        return Ok(None);
    }
    account::find(&conn)
}
