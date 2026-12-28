//! Everything the analytics screen shows, computed in one go from a handful of range scans: no
//! query depends on the number of days or of mods.

mod account;
mod coverage;
mod downloads;
mod endorsements;
mod endorsers;
mod events;
mod figures;
mod horizon;
mod mods;
mod pace;
mod range;
mod readings;
mod scope;
mod series;
mod summary;
mod updates;
mod videos;

use jiff::civil::Date;
use rusqlite::Connection;

use self::account::AccountReadings;
use self::coverage::Coverage;
use self::downloads::Downloads;
use self::endorsements::Endorsements;
use self::events::Events;
use self::horizon::{Horizon, Life};
use self::range::Period;
use self::readings::Readings;
use self::scope::Scope;
use self::series::Sources;
use self::summary::Summary;
use crate::clock::Clock;
use crate::domain::{Analytics, AnalyticsCoverage, AnalyticsPeriod, AnalyticsQuery, DayRange};
use crate::error::CoreResult;
use crate::storage;

pub fn load(conn: &Connection, clock: &dyn Clock, query: &AnalyticsQuery) -> CoreResult<Analytics> {
    let tracking = storage::account::require(conn)?;
    let scope = Scope::load(conn, clock, &query.scope)?;
    let horizon = Horizon {
        today: clock.today(),
        read_until: tracking.last_sync_at.map(|at| clock.day_of(at)),
        life: Life::of(&scope),
    };
    // The counters of the account do not depend on when the mods were public.
    let of_account = resolve(conn, clock, &scope, query.period, horizon.today)?;
    let period = of_account.during(horizon.life);
    let range = period.range;
    let whole = of_account.whole();

    let downloads = Downloads::load(conn, &scope)?;
    let gains = downloads.by_mod(conn, &scope, range)?;
    let downloads = downloads.by_day(conn, &scope, whole, horizon)?;
    let coverage_of = |range| Coverage::of(&scope, clock, horizon, range);
    let coverage = coverage_of(range);
    let endorsements = Endorsements::load(conn, clock, &scope, whole, &coverage)?;
    let counters = AccountReadings::load(conn, whole, horizon)?;
    let events = Events::load(conn, clock, &scope, range, updates::MAX_DAYS)?;
    let (updates, updates_total) = updates::effects(conn, clock, &scope, &events, range, horizon)?;

    let summary = Summary {
        period,
        downloads: &downloads,
        endorsements: &endorsements,
        coverage: &coverage,
        previous_coverage: period.compared.ok().map(|days| coverage_of(days.previous)),
    };
    let sources = Sources {
        downloads: &downloads,
        endorsements: &endorsements,
        coverage: &coverage,
        account: &counters,
    };
    let mods = mods::rows(clock, &scope, range, &gains, &endorsements, &coverage);
    let given = coverage.known.map(|known| endorsements.within(known));
    Ok(Analytics {
        range,
        compared_range: period.compared.ok().map(|days| days.current),
        previous_range: period.compared.ok().map(|days| days.previous),
        coverage: describe(range, &downloads, &coverage),
        summary: summary.build(),
        series: series::build(range, &sources),
        events: events.within(&scope, range),
        breakdowns: mods::breakdowns(&mods),
        mods,
        timing: endorsements.timing(coverage.known),
        endorsers: endorsers::stats(conn, &scope, given)?,
        updates,
        updates_total,
        account: account::analytics(conn, &tracking.account, &counters, of_account)?,
        videos: videos::gains(conn, &query.scope, &scope, range)?,
    })
}

fn resolve(
    conn: &Connection,
    clock: &dyn Clock,
    scope: &Scope,
    period: AnalyticsPeriod,
    today: Date,
) -> CoreResult<Period> {
    let first_known = match period {
        AnalyticsPeriod::All => {
            let downloads = downloads::first_day(conn, scope)?;
            let endorsements = coverage::first_day(conn, clock, scope)?;
            downloads.into_iter().chain(endorsements).min()
        }
        _ => None,
    };
    range::resolve(period, today, first_known)
}

fn describe(range: DayRange, downloads: &Readings, coverage: &Coverage) -> AnalyticsCoverage {
    let Horizon {
        read_until, life, ..
    } = downloads.horizon;
    let expected = life.within(range).map(|days| days.last);
    AnalyticsCoverage {
        downloads_from: downloads.starts_on(range).filter(|day| *day > range.first),
        downloads_since: downloads.carried_into(range),
        unobserved_days: downloads.unobserved_days(range),
        read_until: read_until.filter(|day| expected.is_some_and(|last| *day < last)),
        withdrawn_on: life.withdrawn.filter(|day| *day <= range.last),
        endorsements_from: coverage.limited_to,
        endorsements_loading: coverage.loading,
        unread_mods: coverage.unread_mods,
    }
}
