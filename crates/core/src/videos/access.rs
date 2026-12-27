//! What becomes of a channel whose access no longer works.

use jiff::ToSpan;
use jiff::civil::Date;
use rusqlite::Connection;

use crate::clock::Clock;
use crate::error::{CoreResult, ErrorCode, IpcError};
use crate::storage::channels::{self, StoredChannel};

/// Figures may be kept that long after the platform last accepted the access.
const KEPT_DAYS: i32 = 30;

/// Day everything read on the platform is erased. `None` while the access works, as far as is known.
pub fn erased_on(channel: &StoredChannel, clock: &dyn Clock) -> Option<Date> {
    channel
        .last_error
        .as_ref()
        .filter(|error| is_lost(error.code))
        .map(|_| {
            let last_accepted = clock.day_of(channel.authorized_at);
            last_accepted.saturating_add(KEPT_DAYS.days())
        })
}

pub fn is_over(channel: &StoredChannel, clock: &dyn Clock) -> bool {
    erased_on(channel, clock).is_some_and(|day| day <= clock.today())
}

/// Tells whether the channel was erased. A temporary failure does not hide that the access was lost,
/// nor puts the erasure off.
pub fn note_failure(
    conn: &Connection,
    clock: &dyn Clock,
    mut channel: StoredChannel,
    failure: IpcError,
) -> CoreResult<bool> {
    let was_lost = erased_on(&channel, clock).is_some();
    if is_lost(failure.code) || !was_lost {
        channels::mark_failed(conn, channel.id, &failure)?;
        channel.last_error = Some(failure);
    }
    let is_over = is_over(&channel, clock);
    if is_over {
        channels::erase(conn, channel.platform)?;
    }
    Ok(is_over)
}

/// An access that is no longer in the credential store is as lost as one that is refused.
const fn is_lost(code: ErrorCode) -> bool {
    matches!(code, ErrorCode::PlatformRefused | ErrorCode::NotConnected)
}
