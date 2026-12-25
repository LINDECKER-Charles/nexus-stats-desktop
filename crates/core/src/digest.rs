//! Daily digest: which summary is due, and remembering that it was handed out.

use rusqlite::Transaction;

use crate::clock::Clock;
use crate::days;
use crate::domain::DailySummary;
use crate::error::CoreResult;
use crate::queries::summary;
use crate::storage::{account, settings};
use crate::validation;

pub fn take_due(tx: &Transaction<'_>, clock: &dyn Clock) -> CoreResult<Option<DailySummary>> {
    let Some(tracking) = account::find(tx)? else {
        return Ok(None);
    };
    let settings = settings::load(tx)?;
    let today = clock.today();
    let synced_today = tracking
        .last_sync_at
        .is_some_and(|last| clock.day_of(last) == today);
    // Compared for equality: a clock that was ahead must not silence the days that follow.
    let already_sent = |day| tracking.last_digest_day == Some(day);
    if !settings.daily_digest_enabled || !synced_today || already_sent(today) {
        return Ok(None);
    }

    let time_has_passed =
        clock.time_of(clock.now()) >= validation::digest_time(&settings.daily_digest_time)?;
    let due = if time_has_passed {
        Some(summary::of_today(tx, clock)?)
    } else if already_sent(days::previous(today)) {
        None
    } else {
        summary::of_yesterday(tx, clock)?
    };
    if let Some(summary) = &due {
        account::mark_digest_sent(tx, summary.day)?;
    }
    Ok(due)
}
