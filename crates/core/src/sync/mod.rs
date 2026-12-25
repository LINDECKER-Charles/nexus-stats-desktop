//! One synchronisation: read everything from Nexus Mods, then record it in a single transaction.

pub mod backfill;
mod change;
mod collect;
mod outcome;
mod record;

use std::sync::Arc;

use crate::clock::Clock;
use crate::days;
use crate::error::{CoreError, CoreResult};
use crate::nexus::NexusApi;
use crate::storage::{Database, account, mods};

pub use backfill::BackfillOutcome;
pub use outcome::{Notice, SyncOutcome};

/// Days of endorsement history loaded for a mod seen for the first time, today included.
const ENDORSEMENT_BACKFILL_DAYS: i32 = 30;

pub async fn run(
    db: &Database,
    api: &dyn NexusApi,
    clock: Arc<dyn Clock>,
) -> CoreResult<SyncOutcome> {
    let (tracking, known) = db
        .read(|conn| Ok((account::require(conn)?, mods::all(conn)?)))
        .await?;
    let backfill_from =
        clock.start_of(days::window_start(clock.today(), ENDORSEMENT_BACKFILL_DAYS));
    let snapshot = collect::collect(api, tracking.account.member_id, &known, backfill_from).await?;

    db.write(move |tx| {
        // The account may have been replaced or erased while the requests were in flight.
        let current = account::require(tx)?;
        if current.id != tracking.id {
            return Err(CoreError::NotTracking);
        }
        record::record(tx, clock.as_ref(), &current, &snapshot)
    })
    .await
}
