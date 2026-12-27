use rusqlite::Connection;

use super::history::{Scope, history};
use super::{account_gains, summary};
use crate::clock::Clock;
use crate::domain::{Account, AccountTotals, ActivityFilter, Dashboard};
use crate::error::CoreResult;
use crate::storage::convert::count;
use crate::storage::{account, activity, monthly};

const HISTORY_DAYS: i32 = 30;
const RECENT_ACTIVITY: usize = 10;

pub fn load(conn: &Connection, clock: &dyn Clock) -> CoreResult<Dashboard> {
    let account = account::require(conn)?.account;
    Ok(Dashboard {
        totals: totals(conn, &account)?,
        account,
        today: summary::of_today(conn, clock)?,
        history: history(conn, clock, Scope::Account, clock.today(), HISTORY_DAYS)?,
        account_history: account_gains::history(conn, clock.today(), HISTORY_DAYS)?,
        monthly: monthly::latest(conn)?,
        recent_activity: activity::list(conn, ActivityFilter::All, None, RECENT_ACTIVITY)?,
        unread_activity: activity::count_unread(conn)?,
    })
}

fn totals(conn: &Connection, account: &Account) -> CoreResult<AccountTotals> {
    Ok(conn
        .prepare_cached(
            "SELECT COUNT(*) AS mods, COALESCE(SUM(downloads), 0) AS downloads,
                    COALESCE(SUM(endorsements), 0) AS endorsements
             FROM mods WHERE archived_on IS NULL",
        )?
        .query_row([], |row| {
            Ok(AccountTotals {
                mods: row.get("mods")?,
                downloads: count(row, "downloads")?,
                unique_downloads: account.unique_downloads,
                endorsements: count(row, "endorsements")?,
            })
        })?)
}
