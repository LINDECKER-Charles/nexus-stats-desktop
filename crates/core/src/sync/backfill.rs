//! Fills in, a few requests at a time, the past that a synchronisation leaves out: older months
//! and older endorsements. Each answer is recorded on its own with the point it leads to, so an
//! interruption at any moment loses at most the request in flight.

use std::collections::HashSet;

use rusqlite::{Connection, Transaction};

use crate::error::{CoreError, CoreResult};
use crate::nexus::{EndorsementPage, MonthlyPage, NexusApi};
use crate::storage::account::Tracking;
use crate::storage::endorsement_history::{self, HistoryPosition};
use crate::storage::{Database, account, monthly};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BackfillOutcome {
    /// Requests made, refused ones included. Below the budget when there was nothing more to ask.
    pub requests: u32,
    /// Answers recorded. Zero once the whole past is known.
    pub recorded: u32,
    /// The server refused a request, to be slowed down, which ends the run.
    pub rate_limited: bool,
    /// Delay it asked for, when it did.
    pub retry_after_secs: Option<u64>,
}

enum Step {
    Months(u32),
    Endorsements(HistoryPosition),
}

enum Answer {
    Months(MonthlyPage),
    Endorsements(HistoryPosition, EndorsementPage),
}

/// What failed during this run, left alone until the next one so that the rest can progress.
#[derive(Default)]
struct Skipped {
    months: bool,
    mods: HashSet<String>,
}

impl Skipped {
    fn add(&mut self, step: Step) {
        match step {
            Step::Months(_) => self.months = true,
            Step::Endorsements(position) => {
                self.mods.insert(position.mod_uid);
            }
        }
    }
}

pub async fn run(db: &Database, api: &dyn NexusApi, budget: u32) -> CoreResult<BackfillOutcome> {
    let tracking = db.read(account::require).await?;
    let mut outcome = BackfillOutcome::default();
    let mut skipped = Skipped::default();
    while outcome.requests < budget {
        let Some(step) = next_step(db, &skipped).await? else {
            break;
        };
        outcome.requests += 1;
        match request(api, &tracking, &step).await {
            Ok(answer) => {
                if record(db, &tracking, answer).await? {
                    outcome.recorded += 1;
                } else {
                    skipped.add(step);
                }
            }
            Err(CoreError::RateLimited { retry_after_secs }) => {
                outcome.rate_limited = true;
                outcome.retry_after_secs = retry_after_secs;
                break;
            }
            Err(error) => {
                log::warn!("could not read older statistics: {error}");
                if matches!(error, CoreError::Network(_)) {
                    break;
                }
                note_refusal(db, &tracking, &step).await?;
                skipped.add(step);
            }
        }
    }
    Ok(outcome)
}

async fn note_refusal(db: &Database, tracking: &Tracking, step: &Step) -> CoreResult<()> {
    let Step::Endorsements(position) = step else {
        return Ok(());
    };
    let (tracking_id, position) = (tracking.id, position.clone());
    db.write(move |tx| {
        ensure_tracked(tx, tracking_id)?;
        endorsement_history::refused(tx, &position)
    })
    .await
}

/// The account may have been replaced or erased while the request was in flight.
fn ensure_tracked(tx: &Transaction<'_>, tracking_id: i64) -> CoreResult<()> {
    if account::require(tx)?.id == tracking_id {
        Ok(())
    } else {
        Err(CoreError::NotTracking)
    }
}

async fn next_step(db: &Database, skipped: &Skipped) -> CoreResult<Option<Step>> {
    let page = db.read(monthly::next_page).await?;
    if let Some(page) = page.filter(|_| !skipped.months) {
        return Ok(Some(Step::Months(page)));
    }
    let pending = db.read(endorsement_history::pending).await?;
    Ok(pending
        .into_iter()
        .find(|position| !skipped.mods.contains(&position.mod_uid))
        .map(Step::Endorsements))
}

async fn request(api: &dyn NexusApi, tracking: &Tracking, step: &Step) -> CoreResult<Answer> {
    match step {
        Step::Months(page) => api
            .monthly_downloads(tracking.account.member_id, *page)
            .await
            .map(Answer::Months),
        Step::Endorsements(position) => api
            .endorsements_before(&position.mod_uid, position.cursor.as_deref())
            .await
            .map(|page| Answer::Endorsements(position.clone(), page)),
    }
}

/// `false` when the answer brought nothing new and asking again would not either.
async fn record(db: &Database, tracking: &Tracking, answer: Answer) -> CoreResult<bool> {
    let tracking_id = tracking.id;
    db.write(move |tx| {
        ensure_tracked(tx, tracking_id)?;
        match answer {
            Answer::Months(page) => record_months(tx, &page),
            Answer::Endorsements(position, page) => {
                endorsement_history::record(tx, &position, &page).map(|()| true)
            }
        }
    })
    .await
}

fn record_months(tx: &Transaction<'_>, page: &MonthlyPage) -> CoreResult<bool> {
    let conn: &Connection = tx;
    let before = monthly::known(conn)?;
    monthly::record(conn, page)?;
    Ok(!page.has_older || monthly::known(conn)? > before)
}
