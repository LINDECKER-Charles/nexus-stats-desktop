use super::support::{AUTHOR, World, day};
use crate::domain::{
    AccountDayPoint, AccountGains, AnalyticsPeriod, AnalyticsQuery, AnalyticsScope, SyncReport,
};

const fn gains(kudos: i64, profile_views: i64) -> AccountGains {
    AccountGains {
        kudos,
        profile_views,
        since: None,
    }
}

async fn read(world: &World, now: &str, kudos: u32, profile_views: u32) -> SyncReport {
    {
        let mut remote = world.api.remote();
        let account = remote.accounts.get_mut(&AUTHOR).unwrap();
        account.kudos = kudos;
        account.profile_views = profile_views;
    }
    world.sync_at(now).await.report
}

async fn followed(now: &str, kudos: u32, profile_views: u32) -> World {
    let world = World::new(now);
    world.api.remote().add_mod("a", 100);
    world.track(AUTHOR).await;
    read(&world, now, kudos, profile_views).await;
    world
}

#[tokio::test]
async fn a_day_gains_what_moved_since_the_previous_one() {
    let world = followed("2026-03-08T12:00:00Z", 10, 500).await;
    let today = world.service.dashboard().await.unwrap().today;
    assert_eq!(today.account_gains, None, "nothing to compare with yet");

    read(&world, "2026-03-09T12:00:00Z", 12, 540).await;
    read(&world, "2026-03-10T09:00:00Z", 12, 545).await;
    read(&world, "2026-03-10T18:00:00Z", 11, 551).await;

    let dashboard = world.service.dashboard().await.unwrap();
    assert_eq!(dashboard.today.account_gains, Some(gains(-1, 11)));
    assert_eq!(dashboard.today.previous_account_gains, Some(gains(2, 40)));
    let last: Vec<_> = dashboard.account_history[26..]
        .iter()
        .map(|point| (point.day, point.gains))
        .collect();
    assert_eq!(
        last,
        [
            (day("2026-03-07"), None),
            (day("2026-03-08"), None),
            (day("2026-03-09"), Some(gains(2, 40))),
            (day("2026-03-10"), Some(gains(-1, 11))),
        ]
    );
    let yesterday = world.service.daily_summary(day("2026-03-09")).await;
    let yesterday = yesterday.unwrap();
    assert_eq!(yesterday.account_gains, Some(gains(2, 40)));
    assert_eq!(yesterday.previous_account_gains, None);
}

#[tokio::test]
async fn after_several_days_off_the_gain_says_since_when() {
    let world = followed("2026-03-05T12:00:00Z", 10, 500).await;
    read(&world, "2026-03-10T12:00:00Z", 13, 620).await;

    let dashboard = world.service.dashboard().await.unwrap();
    let caught_up = Some(AccountGains {
        kudos: 3,
        profile_views: 120,
        since: Some(day("2026-03-05")),
    });
    assert_eq!(dashboard.today.account_gains, caught_up);
    assert_eq!(dashboard.today.previous_account_gains, None);
    assert_eq!(dashboard.account_history[28].gains, None);

    world.clock.set("2026-03-11T08:00:00Z");
    let today = world.service.dashboard().await.unwrap().today;
    assert_eq!(today.account_gains, None, "not read yet today");
    assert_eq!(today.previous_account_gains, caught_up);
}

#[tokio::test]
async fn an_account_without_any_mod_is_followed_too() {
    let world = World::new("2026-03-09T12:00:00Z");
    world.track_and_sync().await;
    read(&world, "2026-03-10T12:00:00Z", 1, 8).await;
    let today = world.service.dashboard().await.unwrap().today;
    assert!(!today.observed);
    assert_eq!(today.account_gains, Some(gains(1, 8)));
}

#[tokio::test]
async fn a_synchronisation_reports_what_moved_since_the_previous_one() {
    let world = World::new("2026-03-10T09:00:00Z");
    world.track(AUTHOR).await;
    let first = read(&world, "2026-03-10T09:00:00Z", 10, 500).await;
    assert_eq!(
        first,
        SyncReport::default(),
        "the first one announces nothing"
    );
    let second = read(&world, "2026-03-10T10:00:00Z", 9, 507).await;
    assert_eq!((second.kudos_gained, second.profile_views_gained), (-1, 7));
}

/// Two screens, one figure.
#[tokio::test]
async fn the_dashboard_and_the_analytics_agree() {
    let world = followed("2026-02-20T12:00:00Z", 10, 500).await;
    for (now, kudos, views) in [
        ("2026-02-21T12:00:00Z", 11, 530),
        ("2026-02-27T12:00:00Z", 15, 700),
        ("2026-02-28T12:00:00Z", 14, 700),
        ("2026-03-09T12:00:00Z", 20, 950),
        ("2026-03-10T12:00:00Z", 20, 951),
    ] {
        read(&world, now, kudos, views).await;
    }
    let query = AnalyticsQuery {
        period: AnalyticsPeriod::Days { count: 30 },
        scope: AnalyticsScope::All,
    };
    let series = world.service.analytics(query).await.unwrap().series;
    let analysed: Vec<_> = series[0]
        .points
        .iter()
        .map(|point| {
            (
                point.range.first,
                point.kudos.gained,
                point.profile_views.gained,
            )
        })
        .collect();
    let history = world.service.dashboard().await.unwrap().account_history;
    let shown: Vec<_> = history
        .iter()
        .map(|AccountDayPoint { day, gains }| {
            (
                *day,
                gains.map(|gains| gains.kudos),
                gains.map(|gains| gains.profile_views),
            )
        })
        .collect();
    assert_eq!(shown, analysed);
}
