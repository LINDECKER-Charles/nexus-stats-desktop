//! Turns the single database of the versions that followed one account only into the one of its
//! profile. The next step is always deduced from what is on the disk, and each one is atomic: an
//! interruption at any moment is resumed at the next start, without losing or copying anything.

use rusqlite::{Connection, TransactionBehavior};

use super::files::{self, DataFiles};
use crate::domain::{Account, Settings};
use crate::error::{CoreError, CoreResult};
use crate::storage::profiles::{self, StoredProfile};
use crate::storage::{account, migrations, settings};

#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// Copies the settings and declares the profile, in a single transaction.
    Register(Former),
    /// Gives the database its new place.
    Relocate(u32),
    /// Deletes a database that followed no account.
    Discard,
}

/// What the former database holds besides statistics.
#[derive(Debug, Clone, PartialEq)]
pub struct Former {
    account: Option<Account>,
    settings: Option<Settings>,
}

pub fn run(app: &mut Connection, files: &DataFiles) -> CoreResult<()> {
    while let Some(step) = next_step(app, files)? {
        apply(app, files, step)?;
    }
    Ok(())
}

pub fn next_step(app: &Connection, files: &DataFiles) -> CoreResult<Option<Step>> {
    if !files.former().exists() {
        return Ok(None);
    }
    let followed = profiles::list(app)?;
    let is_stored = |profile: &StoredProfile| files.profile(profile.account.member_id).exists();
    if !followed.is_empty() && followed.iter().all(is_stored) {
        // Written by an older version that was started again: what is followed now prevails.
        log::warn!("a former database is left aside: profiles are already followed");
        return Ok(None);
    }
    let Some(former) = read_undamaged(files)? else {
        return Ok(None);
    };
    let missing_settings = former.settings.is_some() && settings::find(app)?.is_none();
    let Some(member_id) = former.account.as_ref().map(|account| account.member_id) else {
        return Ok(Some(if missing_settings {
            Step::Register(former)
        } else {
            Step::Discard
        }));
    };
    if profiles::erasures(app)?.contains(&member_id) {
        // Registering it would keep the content that was to disappear.
        log::warn!("a former database is left aside until the files of its profile are erased");
        return Ok(None);
    }
    if followed.is_empty() {
        return Ok(Some(Step::Register(former)));
    }
    let registered = followed
        .iter()
        .any(|profile| profile.account.member_id == member_id);
    if registered && !files.profile(member_id).exists() {
        return Ok(Some(Step::Relocate(member_id)));
    }
    Ok(None)
}

pub fn apply(app: &mut Connection, files: &DataFiles, step: Step) -> CoreResult<()> {
    match step {
        Step::Register(former) => register(app, &former),
        Step::Relocate(member_id) => {
            files::relocate(&files.former(), &files.profile(member_id))?;
            log::info!("the former database became the one of its profile");
            Ok(())
        }
        Step::Discard => files::erase(&files.former()),
    }
}

/// Erases the database left by an older version for this account, when there is one: it would bring
/// the profile back. Fails while another program uses it; a damaged one will never be adopted.
pub fn erase_former_of(files: &DataFiles, member_id: u32) -> CoreResult<()> {
    if !files.former().exists() {
        return Ok(());
    }
    let former = match read(files) {
        Err(CoreError::Damaged(_)) => return Ok(()),
        outcome => outcome?,
    };
    let owner = former.account.map(|account| account.member_id);
    if owner == Some(member_id) {
        files::erase(&files.former())?;
    }
    Ok(())
}

fn register(app: &mut Connection, former: &Former) -> CoreResult<()> {
    let tx = app.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if let Some(former) = &former.settings
        && settings::find(&tx)?.is_none()
    {
        settings::save(&tx, former)?;
    }
    if let Some(account) = &former.account {
        profiles::insert(&tx, account)?;
    }
    Ok(tx.commit()?)
}

/// Leaves a single, complete file behind: after a brutal stop the latest readings are still in the
/// journal beside it, and moving the database alone would lose them.
/// `None` when it is damaged: nothing can be taken from it, and it must not prevent the start.
fn read_undamaged(files: &DataFiles) -> CoreResult<Option<Former>> {
    match read(files) {
        Err(CoreError::Damaged(error)) => {
            log::error!("a former database is left aside, as it cannot be read: {error}");
            Ok(None)
        }
        outcome => outcome.map(Some),
    }
}

fn read(files: &DataFiles) -> CoreResult<Former> {
    let conn = Connection::open(files.former())?;
    let mode: String =
        conn.pragma_update_and_check(None, "journal_mode", "DELETE", |row| row.get(0))?;
    if !mode.eq_ignore_ascii_case("delete") {
        return Err(CoreError::Storage(
            "another program is using the database".to_owned(),
        ));
    }
    if migrations::version(&conn)? == 0 {
        return Ok(Former {
            account: None,
            settings: None,
        });
    }
    Ok(Former {
        account: account::find(&conn)?.map(|tracking| tracking.account),
        settings: settings::find(&conn)?,
    })
}
