//! Several profiles side by side.

use std::sync::Arc;
use std::time::Duration;

use super::profile_support::{Installation, NOW, active};
use super::support::{AUTHOR, Gate, OTHER_AUTHOR, account};
use crate::domain::{
    ActivityFilter, AlertRuleDraft, AlertTrigger, AnalyticsPeriod, AnalyticsQuery, AnalyticsScope,
    LanguagePreference, Metric, Settings,
};
use crate::error::CoreError;
use crate::profiles::MAX_PROFILES;
use crate::service::StatsService;

async fn mods_of(service: &StatsService) -> Vec<String> {
    let mods = service.mods().await.unwrap();
    mods.into_iter().map(|item| item.reference.uid).collect()
}

#[tokio::test]
async fn finds_an_account_by_name_or_address() {
    let profiles = Installation::new(NOW).open();
    for query in [
        " some author ",
        "https://www.nexusmods.com/profile/Some%20Author/mods",
        "nexusmods.com/users/101",
    ] {
        let found = profiles.find_account(query).await.unwrap();
        assert_eq!(found.member_id, AUTHOR, "{query}");
    }
    let unknown = profiles.find_account("Nobody").await;
    assert!(matches!(unknown, Err(CoreError::AccountNotFound(_))));
    let invalid = profiles.find_account("  ").await;
    assert!(matches!(invalid, Err(CoreError::InvalidInput(_))));
    assert!(profiles.list().is_empty());
}

#[tokio::test]
async fn nothing_recorded_for_one_profile_reaches_another() {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    for member_id in [AUTHOR, OTHER_AUTHOR] {
        profiles.sync(member_id).await.unwrap();
    }
    let first = profiles.service(AUTHOR).await.unwrap();
    let second = profiles.service(OTHER_AUTHOR).await.unwrap();
    let draft = AlertRuleDraft {
        mod_uid: None,
        trigger: AlertTrigger::DailyGain {
            metric: Metric::Downloads,
            threshold: 5,
        },
        enabled: true,
    };
    first.save_alert_rule(None, draft).await.unwrap();

    installation.clock.set("2026-03-10T13:00:00Z");
    {
        let mut remote = installation.api.remote();
        remote.get("a").downloads += 7;
        remote.endorse("a", 1, "2026-03-10T12:30:00Z");
        remote.get("b").downloads += 1_000;
    }
    let report = profiles.sync(AUTHOR).await.unwrap().report;
    assert_eq!((report.downloads_gained, report.new_endorsements), (7, 1));

    assert_eq!(mods_of(&first).await, ["a"]);
    assert_eq!(mods_of(&second).await, ["b"]);
    assert_eq!(second.dashboard().await.unwrap().today.totals.downloads, 0);
    assert_eq!(second.alert_rules().await.unwrap().len(), 5);
    assert_eq!(first.unread_activity().await.unwrap(), 2);
    assert_eq!(second.unread_activity().await.unwrap(), 0);
    let feed = second.activity(ActivityFilter::All, None).await.unwrap();
    assert!(feed.items.is_empty());
    let query = AnalyticsQuery {
        period: AnalyticsPeriod::Year,
        scope: AnalyticsScope::All,
    };
    let analytics = second.analytics(query).await.unwrap();
    let analysed: Vec<_> = analytics
        .mods
        .iter()
        .map(|item| &item.reference.uid)
        .collect();
    assert_eq!(analysed, ["b"]);
}

#[tokio::test]
async fn profiles_and_settings_survive_a_restart() {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    assert_eq!(active(&profiles), Some(OTHER_AUTHOR), "the last one added");
    profiles.activate(AUTHOR).await.unwrap();
    let settings = Settings {
        language: LanguagePreference::Fr,
        follow_unlisted_videos: false,
        ..Settings::default()
    };
    profiles.update_settings(settings.clone()).await.unwrap();
    drop(profiles);

    let profiles = installation.open();
    assert_eq!(profiles.members(), [AUTHOR, OTHER_AUTHOR]);
    assert_eq!(active(&profiles), Some(AUTHOR));
    assert_eq!(profiles.settings(), settings);
}

#[tokio::test]
async fn invalid_settings_are_not_saved() {
    let profiles = Installation::new(NOW).open();
    let invalid = Settings {
        daily_digest_time: "25:00".to_owned(),
        ..Settings::default()
    };
    let result = profiles.update_settings(invalid).await;
    assert!(matches!(result, Err(CoreError::InvalidInput(_))));
    assert_eq!(profiles.settings(), Settings::default());
}

#[tokio::test]
async fn adding_a_known_account_only_shows_it() {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    profiles.sync(AUTHOR).await.unwrap();
    profiles.add(AUTHOR).await.unwrap();
    assert_eq!(profiles.members(), [AUTHOR, OTHER_AUTHOR]);
    assert_eq!(active(&profiles), Some(AUTHOR));
    assert_eq!(
        mods_of(&profiles.service(AUTHOR).await.unwrap()).await,
        ["a"]
    );
}

#[tokio::test]
async fn an_unknown_account_leaves_no_trace() {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    let result = profiles.add(999).await;
    assert!(matches!(result, Err(CoreError::AccountNotFound(_))));
    assert_eq!(profiles.members(), [AUTHOR, OTHER_AUTHOR]);
    assert_eq!(active(&profiles), Some(OTHER_AUTHOR));
    let stored = installation.stored();
    assert!(
        !stored.iter().any(|path| path.contains("999")),
        "{stored:?}"
    );
}

#[tokio::test]
async fn follows_ten_profiles_at_most() {
    let installation = Installation::new(NOW);
    let profiles = installation.open();
    let members = 1..=u32::try_from(MAX_PROFILES).unwrap() + 1;
    for member_id in members.clone() {
        let known = account(member_id, &format!("Author {member_id}"));
        installation.api.remote().accounts.insert(member_id, known);
    }
    for member_id in members.clone().take(MAX_PROFILES) {
        profiles.add(member_id).await.unwrap();
    }
    let refused = profiles.add(*members.end()).await;
    assert!(matches!(refused, Err(CoreError::TooManyProfiles(10))));
    assert_eq!(profiles.list().len(), MAX_PROFILES);
    // Showing one again is not adding it.
    profiles.add(3).await.unwrap();
    assert_eq!(active(&profiles), Some(3));

    profiles.remove(1).await.unwrap();
    profiles.add(*members.end()).await.unwrap();
}

#[tokio::test]
async fn a_profile_is_only_named_when_there_are_several() {
    let installation = Installation::new(NOW);
    let profiles = installation.open();
    profiles.add(AUTHOR).await.unwrap();
    assert_eq!(profiles.distinctive_name(AUTHOR), None);
    profiles.add(OTHER_AUTHOR).await.unwrap();
    let name = profiles.distinctive_name(AUTHOR);
    assert_eq!(name.as_deref(), Some("Some Author"));
}

#[tokio::test]
async fn a_change_of_name_is_remembered() {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    let renamed = account(AUTHOR, "Renamed Author");
    installation.api.remote().accounts.insert(AUTHOR, renamed);
    profiles.sync(AUTHOR).await.unwrap();
    assert_eq!(profiles.list()[0].account.name, "Renamed Author");
    drop(profiles);
    let profiles = installation.open();
    assert_eq!(profiles.list()[0].account.name, "Renamed Author");
}

#[tokio::test]
async fn each_profile_has_its_own_digest() {
    let installation = Installation::new("2026-03-10T19:00:00Z");
    let profiles = installation.with_two_profiles().await;
    for member_id in [AUTHOR, OTHER_AUTHOR] {
        profiles.sync(member_id).await.unwrap();
    }
    installation.clock.set("2026-03-10T20:00:00Z");
    installation.api.remote().get("b").downloads += 3;
    profiles.sync(OTHER_AUTHOR).await.unwrap();
    let digests = profiles.take_due_digests().await;
    let said: Vec<_> = digests
        .iter()
        .map(|digest| {
            let totals = &digest.summary.totals;
            (digest.profile_name.as_str(), totals.downloads)
        })
        .collect();
    assert_eq!(said, [("Some Author", 0), ("Other Author", 3)]);
    assert!(profiles.take_due_digests().await.is_empty());
}

#[tokio::test]
async fn a_profile_that_cannot_be_read_does_not_hold_the_others_back() {
    let installation = Installation::new(NOW);
    let profiles = installation.with_two_profiles().await;
    drop(profiles);
    let broken = installation.files().profile(AUTHOR);
    std::fs::write(&broken, "not a database, but long enough to be read as one").unwrap();

    let profiles = installation.open();
    let error = profiles.sync(AUTHOR).await;
    assert!(matches!(error, Err(CoreError::Damaged(_))));
    profiles.sync(OTHER_AUTHOR).await.unwrap();
    assert_eq!(profiles.list()[0].account.name, "Some Author");

    profiles.remove(AUTHOR).await.unwrap();
    assert!(!broken.exists());
    drop(profiles);

    // A missing file is not replaced by an empty one.
    std::fs::remove_file(installation.files().profile(OTHER_AUTHOR)).unwrap();
    let profiles = installation.open();
    let missing = profiles.service(OTHER_AUTHOR).await;
    assert!(matches!(missing, Err(CoreError::Storage(_))));
    assert!(!installation.files().profile(OTHER_AUTHOR).exists());
}

#[tokio::test]
async fn an_addition_that_waits_for_the_network_holds_nothing_back() {
    let installation = Installation::new(NOW);
    let profiles = Arc::new(installation.with_two_profiles().await);
    let gate = Arc::new(Gate::default());
    *installation.api.account_gate.lock().unwrap() = Some(Arc::clone(&gate));
    let newcomer = account(303, "New Author");
    installation.api.remote().accounts.insert(303, newcomer);
    let adding = Arc::clone(&profiles);
    let addition = tokio::spawn(async move { adding.add(303).await });
    gate.entered.notified().await;

    let changes = async {
        profiles.activate(AUTHOR).await.unwrap();
        profiles.remove(OTHER_AUTHOR).await.unwrap();
    };
    let patience = Duration::from_secs(5);
    tokio::time::timeout(patience, changes).await.unwrap();
    gate.leave.notify_one();
    addition.await.unwrap().unwrap();
    assert_eq!(profiles.members(), [AUTHOR, 303]);
    assert_eq!(active(&profiles), Some(303));
}
