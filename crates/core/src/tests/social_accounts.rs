//! Social accounts of a profile and their followers.

use super::support::{AUTHOR, OTHER_AUTHOR, World, day};
use super::videos::{draft, figures, video};
use crate::domain::{Platform, SocialAccount, SocialAccountDraft, TypedCounter, TypedGain};
use crate::error::{CoreError, CoreResult};

const NOW: &str = "2026-03-10T12:00:00Z";
const YOUTUBE: &str = "https://www.youtube.com/@some";

pub async fn save(
    world: &World,
    id: Option<i64>,
    url: &str,
    name: &str,
) -> CoreResult<SocialAccount> {
    let draft = SocialAccountDraft {
        url: url.to_owned(),
        name: name.to_owned(),
    };
    world.service.save_social_account(id, draft).await
}

async fn accounts(world: &World) -> Vec<SocialAccount> {
    world.service.social_overview().await.unwrap().accounts
}

#[tokio::test]
async fn an_account_takes_the_name_of_its_link_unless_one_is_typed() {
    let world = World::tracking(NOW, 100).await;
    let named = save(&world, None, "youtube.com/@Some/shorts", " My channel ")
        .await
        .unwrap();
    assert_eq!(
        (named.platform, named.url.as_str(), named.name.as_str()),
        (Platform::Youtube, YOUTUBE, "My channel")
    );
    let unnamed = save(&world, None, "https://www.tiktok.com/@some.one", " ")
        .await
        .unwrap();
    assert_eq!(unnamed.name, "some.one");
    assert_eq!(unnamed.followers, None);
    assert_eq!(accounts(&world).await, [named, unnamed]);
}

#[tokio::test]
async fn the_same_account_is_only_recorded_once() {
    let world = World::tracking(NOW, 100).await;
    let first = save(&world, None, YOUTUBE, "").await.unwrap();
    let again = save(&world, None, "https://m.youtube.com/@SOME?view=0", "").await;
    assert!(matches!(again, Err(CoreError::AlreadyExists(_))));

    let second = save(&world, None, "youtube.com/@other", "").await.unwrap();
    let taken = save(&world, Some(second.id), YOUTUBE, "").await;
    assert!(matches!(taken, Err(CoreError::AlreadyExists(_))));

    let renamed = save(&world, Some(first.id), YOUTUBE, "Renamed")
        .await
        .unwrap();
    assert_eq!((renamed.id, renamed.name.as_str()), (first.id, "Renamed"));
    let moved = save(&world, Some(first.id), "tiktok.com/@some", "").await;
    assert!(matches!(moved, Err(CoreError::InvalidInput(_))));
    let unknown = save(&world, Some(99), YOUTUBE, "").await;
    assert!(matches!(unknown, Err(CoreError::InvalidInput(_))));
}

#[tokio::test]
async fn followers_are_compared_with_the_previous_number() {
    let world = World::tracking(NOW, 100).await;
    let id = save(&world, None, YOUTUBE, "").await.unwrap().id;
    world.service.record_followers(id, 1_000).await.unwrap();
    world.clock.set("2026-03-14T12:00:00Z");
    world.service.record_followers(id, 900).await.unwrap();
    world.service.record_followers(id, 990).await.unwrap();
    let expected = TypedCounter {
        value: 990,
        day: day("2026-03-14"),
        gain: Some(TypedGain {
            amount: -10,
            since: day("2026-03-10"),
        }),
    };
    assert_eq!(accounts(&world).await[0].followers, Some(expected));

    world.clock.set(NOW);
    let after_the_clock_went_back = accounts(&world).await[0].followers.unwrap();
    assert_eq!(after_the_clock_went_back.value, 1_000);

    let unknown = world.service.record_followers(99, 1).await;
    assert!(matches!(unknown, Err(CoreError::InvalidInput(_))));
    let absurd = world.service.record_followers(id, u64::MAX).await;
    assert!(matches!(absurd, Err(CoreError::InvalidInput(_))));
}

#[tokio::test]
async fn deleting_an_account_keeps_its_videos() {
    let world = World::tracking(NOW, 100).await;
    let id = save(&world, None, YOUTUBE, "").await.unwrap().id;
    let mut of_account = draft("a-b_C123456", &["a"]);
    of_account.account_id = Some(id);
    of_account.counts = figures(Some(5), None, None);
    let saved = world.service.save_video(None, of_account).await.unwrap();
    assert_eq!(saved.account_id, Some(id));

    world.service.delete_social_account(id).await.unwrap();

    assert!(accounts(&world).await.is_empty());
    let kept = video(&world, saved.id).await;
    assert_eq!(kept.account_id, None);
    assert_eq!(kept.figures, saved.figures);
}

#[tokio::test]
async fn nothing_typed_survives_a_change_of_author() {
    let world = World::tracking(NOW, 100).await;
    let id = save(&world, None, YOUTUBE, "").await.unwrap().id;
    world.service.record_followers(id, 10).await.unwrap();
    // Attached to no mod: only the tables of the videos can erase it.
    let mut alone = draft("a-b_C123456", &[]);
    alone.counts = figures(Some(5), None, None);
    world.service.save_video(None, alone).await.unwrap();

    world.track(OTHER_AUTHOR).await;
    for table in [
        "social_accounts",
        "social_account_stats",
        "videos",
        "video_stats",
    ] {
        assert_eq!(world.rows(table), 0, "{table}");
    }
    let overview = world.service.social_overview().await.unwrap();
    assert!(overview.accounts.is_empty() && overview.videos.is_empty());
    world.track(AUTHOR).await;
    let overview = world.service.social_overview().await.unwrap();
    assert!(overview.accounts.is_empty() && overview.videos.is_empty());
}

#[tokio::test]
async fn needs_a_followed_author() {
    let world = World::new(NOW);
    let overview = world.service.social_overview().await;
    assert!(matches!(overview, Err(CoreError::NotTracking)));
    let saved = save(&world, None, YOUTUBE, "").await;
    assert!(matches!(saved, Err(CoreError::NotTracking)));
}
