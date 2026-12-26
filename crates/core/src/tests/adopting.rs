//! The single database of the first versions becomes the one of its profile. The fixture was written
//! by the code that used schema 2: two mods read on two days, four alert rules, changed settings.

use std::path::Path;

use rusqlite::Connection;

use super::profile_support::{Installation, active};
use super::support::{AUTHOR, at};
use crate::domain::{ActivityFilter, ActivityPage, AlertRule, Dashboard, LanguagePreference};
use crate::domain::{ModDetail, Settings};
use crate::error::CoreError;
use crate::profiles::Profiles;
use crate::profiles::adoption::{self, Step};
use crate::service::StatsService;
use crate::storage::{self, Schema, migrations};

const NOW: &str = "2026-03-10T12:00:00Z";
pub const FORMER: &[u8] = include_bytes!("fixtures/nexus-stats-v2.db");
const ADOPTED: [&str; 2] = ["app.db", "profiles/101.db"];

fn former_settings() -> Settings {
    Settings {
        language: LanguagePreference::Fr,
        sync_interval_minutes: 45,
        daily_digest_time: "18:30".to_owned(),
        close_to_tray: false,
        ..Settings::default()
    }
}

/// An installation of the former version, closed properly.
pub fn installed() -> Installation {
    let installation = Installation::new(NOW);
    let database = installation.files().former();
    std::fs::write(&database, FORMER).unwrap();
    journaled(&database);
    installation
}

pub fn journaled(database: &Path) -> Connection {
    let conn = Connection::open(database).unwrap();
    conn.pragma_update(None, "journal_mode", "WAL").unwrap();
    conn
}

type Figures = (
    Dashboard,
    ModDetail,
    Vec<AlertRule>,
    ActivityPage,
    Option<jiff::Timestamp>,
);

async fn figures(service: &StatsService) -> Figures {
    (
        service.dashboard().await.unwrap(),
        service.mod_detail("a").await.unwrap(),
        service.alert_rules().await.unwrap(),
        service.activity(ActivityFilter::All, None).await.unwrap(),
        service.last_sync_at().await.unwrap(),
    )
}

/// What the former version would have shown.
async fn expected() -> Figures {
    let reference = Installation::new(NOW);
    let database = reference.files().former();
    std::fs::write(&database, FORMER).unwrap();
    let service =
        StatsService::open(&database, reference.api.clone(), reference.clock.clone()).unwrap();
    figures(&service).await
}

async fn assert_adopted(profiles: &Profiles) {
    assert_eq!(profiles.members(), [AUTHOR]);
    assert_eq!(active(profiles), Some(AUTHOR));
    assert_eq!(profiles.settings(), former_settings());
    let service = profiles.service(AUTHOR).await.unwrap();
    assert_eq!(figures(&service).await, expected().await);
}

#[tokio::test]
async fn an_interruption_after_any_step_loses_and_repeats_nothing() {
    for completed in 0..=2 {
        let installation = installed();
        let files = installation.files();
        {
            let mut app = storage::connect(&files.application(), Schema::Application).unwrap();
            for index in 0..completed {
                let step = adoption::next_step(&app, &files).unwrap().unwrap();
                assert_eq!(matches!(step, Step::Register(_)), index == 0);
                adoption::apply(&mut app, &files, step).unwrap();
            }
        }
        assert_eq!(files.former().exists(), completed < 2, "{completed} steps");

        let profiles = installation.open();
        assert_adopted(&profiles).await;
        assert_eq!(
            profiles
                .service(AUTHOR)
                .await
                .unwrap()
                .last_sync_at()
                .await
                .unwrap(),
            Some(at("2026-03-10T09:00:00Z"))
        );
        drop(profiles);

        assert_eq!(installation.stored(), ADOPTED, "{completed} steps");
        assert_adopted(&installation.open()).await;
    }
}

#[tokio::test]
async fn the_history_goes_on_where_it_stopped() {
    let installation = installed();
    {
        let mut remote = installation.api.remote();
        remote.add_mod("a", 5_200);
        remote.add_mod("b", 52);
    }
    let profiles = installation.open();
    let report = profiles.sync(AUTHOR).await.unwrap().report;
    assert_eq!((report.downloads_gained, report.new_mods), (80, 0));
    let today = profiles
        .service(AUTHOR)
        .await
        .unwrap()
        .dashboard()
        .await
        .unwrap()
        .today;
    assert_eq!(today.totals.downloads, 200 + 12);
}

/// Killed while it was running: the last readings are only in the journal beside the database.
#[tokio::test]
async fn readings_still_in_the_journal_are_kept() {
    let running = Installation::new(NOW);
    let source = running.files().former();
    std::fs::write(&source, FORMER).unwrap();
    let conn = journaled(&source);
    conn.pragma_update(None, "wal_autocheckpoint", 0).unwrap();
    conn.execute("UPDATE mods SET downloads = 6000 WHERE uid = 'a'", [])
        .unwrap();

    let killed = Installation::new(NOW);
    let database = killed.files().former();
    std::fs::copy(&source, &database).unwrap();
    std::fs::copy(
        source.with_extension("db-wal"),
        database.with_extension("db-wal"),
    )
    .unwrap();

    let profiles = killed.open();
    let detail = profiles
        .service(AUTHOR)
        .await
        .unwrap()
        .mod_detail("a")
        .await;
    assert_eq!(detail.unwrap().overview.downloads, 6_000);
    drop(profiles);
    assert_eq!(killed.stored(), ADOPTED);
}

#[tokio::test]
async fn a_database_in_use_is_adopted_once_released() {
    let installation = installed();
    let conn = journaled(&installation.files().former());
    conn.query_row("SELECT COUNT(*) FROM mods", [], |_| Ok(()))
        .unwrap();
    assert!(matches!(
        installation.try_open(),
        Err(CoreError::Storage(_))
    ));
    drop(conn);
    assert_adopted(&installation.open()).await;
}

#[tokio::test]
async fn settings_changed_since_are_not_brought_back() {
    let installation = installed();
    let profiles = installation.open();
    profiles.update_settings(Settings::default()).await.unwrap();
    profiles.remove(AUTHOR).await.unwrap();
    drop(profiles);
    let profiles = installation.open();
    assert!(
        profiles.list().is_empty(),
        "a removed profile stays removed"
    );
    assert_eq!(profiles.settings(), Settings::default());
}

#[tokio::test]
async fn without_an_account_only_the_settings_are_kept() {
    for completed in 0..=2 {
        let installation = installed();
        let files = installation.files();
        journaled(&files.former())
            .execute("DELETE FROM account", [])
            .unwrap();
        {
            let mut app = storage::connect(&files.application(), Schema::Application).unwrap();
            for _ in 0..completed {
                let step = adoption::next_step(&app, &files).unwrap().unwrap();
                adoption::apply(&mut app, &files, step).unwrap();
            }
        }
        let profiles = installation.open();
        assert!(profiles.list().is_empty());
        assert_eq!(profiles.settings(), former_settings());
        drop(profiles);
        assert_eq!(installation.stored(), ["app.db"]);
    }
}

#[tokio::test]
async fn the_very_first_schema_is_adopted_too() {
    let installation = Installation::new(NOW);
    {
        let mut conn = journaled(&installation.files().former());
        migrations::apply(&mut conn, &migrations::PROFILE[..1]).unwrap();
        conn.execute(
            "INSERT INTO account (member_id, name, avatar_url, profile_url, public_mod_count,
                                  unique_downloads, kudos, profile_views)
             VALUES (101, 'Some Author', '', '', 1, 1, 1, 1)",
            [],
        )
        .unwrap();
    }
    let profiles = installation.open();
    assert_eq!(profiles.members(), [AUTHOR]);
    assert_eq!(profiles.settings(), Settings::default());
    assert!(
        profiles
            .service(AUTHOR)
            .await
            .unwrap()
            .mods()
            .await
            .unwrap()
            .is_empty()
    );
}
