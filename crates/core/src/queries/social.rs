//! Social accounts and videos of the profile.

use jiff::civil::Date;
use rusqlite::Connection;

use super::{typed, videos};
use crate::clock::Clock;
use crate::domain::{SocialAccount, SocialOverview, Video};
use crate::error::{CoreError, CoreResult};
use crate::storage::social_accounts;
use crate::storage::videos::Selection;

pub fn overview(conn: &Connection, clock: &dyn Clock) -> CoreResult<SocialOverview> {
    let videos: Vec<Video> = videos::histories(conn, clock, Selection::All)?
        .into_iter()
        .map(|history| history.video)
        .collect();
    Ok(SocialOverview {
        accounts: accounts(conn, clock.today())?,
        totals: videos::totals(videos.iter()),
        videos,
    })
}

pub fn account(conn: &Connection, clock: &dyn Clock, id: i64) -> CoreResult<SocialAccount> {
    accounts(conn, clock.today())?
        .into_iter()
        .find(|account| account.id == id)
        .ok_or_else(|| CoreError::InvalidInput(format!("no social account {id}")))
}

fn accounts(conn: &Connection, today: Date) -> CoreResult<Vec<SocialAccount>> {
    let mut followers = social_accounts::followers(conn, today)?;
    Ok(social_accounts::all(conn)?
        .into_iter()
        .map(|stored| SocialAccount {
            followers: followers
                .remove(&stored.id)
                .and_then(|readings| typed::latest(readings.into_iter())),
            id: stored.id,
            platform: stored.platform,
            url: stored.url,
            name: stored.name,
        })
        .collect())
}
