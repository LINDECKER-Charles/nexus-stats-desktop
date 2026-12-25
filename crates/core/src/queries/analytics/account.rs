//! Counters that only exist for the whole account.

use jiff::civil::Date;
use rusqlite::Connection;

use super::figures::{signed, unique_share};
use super::horizon::Horizon;
use super::range::Period;
use super::readings::Readings;
use super::summary::compared_gain;
use crate::domain::{Account, AccountAnalytics, AccountCounter, AnalyticsMonth, DayRange};
use crate::error::CoreResult;
use crate::storage::account_stats::{self, AccountReading};
use crate::storage::monthly;

pub struct AccountReadings {
    pub unique_downloads: Readings,
    pub kudos: Readings,
    pub profile_views: Readings,
}

impl AccountReadings {
    pub fn load(conn: &Connection, range: DayRange, horizon: Horizon) -> CoreResult<Self> {
        let readings = account_stats::readings(conn, range.first, range.last)?;
        let of = |counter: fn(&AccountReading) -> u64| {
            let values = readings.iter().map(|row| (row.day, signed(counter(row))));
            Readings::of_values(values, horizon.of_account())
        };
        Ok(Self {
            unique_downloads: of(|row| row.unique_downloads),
            kudos: of(|row| row.kudos),
            profile_views: of(|row| row.profile_views),
        })
    }
}

pub fn analytics(
    conn: &Connection,
    account: &Account,
    readings: &AccountReadings,
    period: Period,
) -> CoreResult<AccountAnalytics> {
    let range = period.range;
    let counter = |total: u64, readings: &Readings| AccountCounter {
        total,
        gained: compared_gain(readings, period),
        from: readings.starts_on(range).filter(|day| *day > range.first),
    };
    Ok(AccountAnalytics {
        unique_downloads: counter(account.unique_downloads, &readings.unique_downloads),
        kudos: counter(account.kudos.into(), &readings.kudos),
        profile_views: counter(account.profile_views.into(), &readings.profile_views),
        monthly: months(conn, readings.kudos.horizon.today)?,
        monthly_loading: monthly::next_page(conn)?.is_some(),
    })
}

fn months(conn: &Connection, today: Date) -> CoreResult<Vec<AnalyticsMonth>> {
    let current = (i32::from(today.year()), i32::from(today.month()));
    Ok(monthly::all(conn)?
        .into_iter()
        .map(|point| AnalyticsMonth {
            year: point.year,
            month: point.month,
            downloads: point.downloads,
            unique_downloads: point.unique_downloads,
            unique_share: unique_share(point.unique_downloads, point.downloads),
            in_progress: i32::try_from(point.month)
                .is_ok_and(|month| (point.year, month) == current),
        })
        .collect())
}
