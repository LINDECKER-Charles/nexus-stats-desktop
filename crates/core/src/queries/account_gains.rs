//! What the counters of the whole account gained, day by day. Nexus Mods does not date them: each
//! reading is compared with the previous one, however old it is.

use std::collections::HashMap;

use jiff::civil::Date;
use rusqlite::Connection;

use crate::counters::difference;
use crate::days;
use crate::domain::{AccountDayPoint, AccountGains};
use crate::error::CoreResult;
use crate::storage::account_stats::{self, AccountReading};

/// Days without a reading are left out, and so is the first one ever.
pub fn by_day(
    conn: &Connection,
    first: Date,
    last: Date,
) -> CoreResult<HashMap<Date, AccountGains>> {
    let readings = account_stats::readings(conn, first, last)?;
    let gains = readings
        .windows(2)
        .filter_map(|pair| match pair {
            [before, after] => Some((after.day, between(before, after))),
            _ => None,
        })
        .collect();
    Ok(gains)
}

/// One point per calendar day, oldest first.
pub fn history(conn: &Connection, last: Date, length: i32) -> CoreResult<Vec<AccountDayPoint>> {
    let gains = by_day(conn, days::window_start(last, length), last)?;
    Ok(days::window(last, length)
        .map(|day| AccountDayPoint {
            day,
            gains: gains.get(&day).copied(),
        })
        .collect())
}

fn between(before: &AccountReading, after: &AccountReading) -> AccountGains {
    AccountGains {
        kudos: difference(after.kudos, before.kudos),
        profile_views: difference(after.profile_views, before.profile_views),
        since: days::gap_before(after.day, Some(before.day)),
    }
}
