use super::support::{AUTHOR, World};
use crate::domain::{ActivityFilter, ActivityPage};
use crate::error::CoreError;

async fn page(world: &World, cursor: Option<String>) -> ActivityPage {
    let filter = ActivityFilter::Endorsements;
    world.service.activity(filter, cursor).await.unwrap()
}

#[tokio::test]
async fn pages_are_stable_and_complete() {
    let world = World::tracking("2026-03-10T09:00:00Z", 1).await;
    for member in 1..=65 {
        // Several endorsements share the same second, across a page boundary.
        let when = format!("2026-03-10T09:{:02}:00Z", 10 + member / 10);
        world.api.remote().endorse("a", member, &when);
    }
    world.sync_at("2026-03-10T10:00:00Z").await;

    let first = page(&world, None).await;
    assert_eq!(first.unread, 66, "65 endorsements and a milestone");
    // An item that arrives while the user scrolls must not shift the next pages.
    world.api.remote().endorse("a", 100, "2026-03-10T09:59:00Z");
    world.sync_at("2026-03-10T10:30:00Z").await;
    let second = page(&world, first.next_cursor).await;
    let third = page(&world, second.next_cursor).await;
    assert_eq!(third.next_cursor, None);

    let pages = [first.items, second.items, third.items];
    assert_eq!(pages.each_ref().map(Vec::len), [30, 30, 5]);
    let keys: Vec<_> = pages
        .iter()
        .flatten()
        .map(|item| (item.occurred_at, item.id))
        .collect();
    assert!(keys.is_sorted_by(|a, b| a > b));

    world.service.mark_activity_read().await.unwrap();
    assert_eq!(page(&world, None).await.unread, 0);
}

#[tokio::test]
async fn refuses_a_cursor_it_did_not_issue() {
    let world = World::new("2026-03-10T09:00:00Z");
    world.service.track_account(AUTHOR).await.unwrap();
    for cursor in ["", "12", "a_b", "1_2_3"] {
        let result = world
            .service
            .activity(ActivityFilter::All, Some(cursor.to_owned()))
            .await;
        assert!(
            matches!(result, Err(CoreError::InvalidInput(_))),
            "{cursor}"
        );
    }
}
