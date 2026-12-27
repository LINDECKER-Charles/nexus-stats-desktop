//! Videos about the mods.

use super::social_accounts::save as save_account;
use super::support::{World, day};
use crate::domain::{Video, VideoCounts, VideoDraft};
use crate::error::CoreError;

pub const NOW: &str = "2026-03-10T12:00:00Z";
pub const FIRST: &str = "a-b_C123456";
pub const SECOND: &str = "zzzzzzzzzzz";

pub fn figures(views: Option<u64>, likes: Option<u64>, comments: Option<u64>) -> VideoCounts {
    VideoCounts {
        views,
        likes,
        comments,
    }
}

/// A `YouTube` video without any figure.
pub fn draft(id: &str, mods: &[&str]) -> VideoDraft {
    VideoDraft {
        url: format!("https://youtu.be/{id}"),
        title: format!("Video {id}"),
        thumbnail_url: None,
        published_on: None,
        account_id: None,
        mod_uids: mods.iter().map(ToString::to_string).collect(),
        counts: VideoCounts::default(),
    }
}

pub async fn video(world: &World, id: i64) -> Video {
    let overview = world.service.social_overview().await.unwrap();
    overview
        .videos
        .into_iter()
        .find(|video| video.id == id)
        .unwrap()
}

pub async fn add(world: &World, draft: VideoDraft) -> Video {
    world.service.save_video(None, draft).await.unwrap()
}

/// Mods `a` and `b`.
pub async fn two_mods() -> World {
    let world = World::new(NOW);
    for uid in ["a", "b"] {
        world.api.remote().add_mod(uid, 100);
    }
    world.track_and_sync().await;
    world
}

#[tokio::test]
async fn two_forms_of_a_link_are_one_video() {
    let world = two_mods().await;
    let saved = add(&world, draft(FIRST, &["b", "a", "a"])).await;
    assert_eq!(
        saved.url,
        format!("https://www.youtube.com/watch?v={FIRST}")
    );
    let names: Vec<_> = saved.mods.iter().map(|item| item.uid.as_str()).collect();
    assert_eq!(names, ["a", "b"]);

    let mut again = draft(FIRST, &[]);
    again.url = format!("https://www.youtube.com/shorts/{FIRST}?feature=share");
    let refused = world.service.save_video(None, again).await;
    assert!(matches!(refused, Err(CoreError::AlreadyExists(_))));
    let overview = world.service.social_overview().await.unwrap();
    assert_eq!(overview.videos, [saved]);
}

#[tokio::test]
async fn a_video_can_be_changed_but_not_turned_into_another_one() {
    let world = two_mods().await;
    let mut described = draft(FIRST, &["a"]);
    described.counts = figures(Some(10), Some(1), None);
    let saved = add(&world, described).await;
    add(&world, draft(SECOND, &[])).await;

    let mut changed = draft(FIRST, &["b"]);
    " New title ".clone_into(&mut changed.title);
    changed.published_on = Some(day("2026-01-05"));
    changed.thumbnail_url = Some("https://i.ytimg.com/vi/x/hqdefault.jpg".to_owned());
    let changed = world.service.save_video(Some(saved.id), changed).await;
    let changed = changed.unwrap();
    assert_eq!(changed.title, "New title");
    assert_eq!(changed.published_on, Some(day("2026-01-05")));
    assert!(changed.thumbnail_url.is_some());
    assert_eq!(changed.mods[0].uid, "b");
    assert_eq!(changed.figures, saved.figures, "left empty, they stay");

    for (id, other) in [(saved.id, SECOND), (saved.id, "newnewnew11"), (99, FIRST)] {
        let refused = world.service.save_video(Some(id), draft(other, &[])).await;
        assert!(
            matches!(refused, Err(CoreError::InvalidInput(_))),
            "{id} {other}"
        );
    }
}

#[tokio::test]
async fn refuses_what_does_not_make_sense() {
    let world = two_mods().await;
    let tiktok = save_account(&world, None, "tiktok.com/@some", "").await;
    let tiktok = tiktok.unwrap().id;
    let with = |change: &dyn Fn(&mut VideoDraft)| {
        let mut draft = draft(FIRST, &["a"]);
        change(&mut draft);
        draft
    };
    let absurd = (1 << 53) + 1;
    for draft in [
        with(&|draft| "  ".clone_into(&mut draft.title)),
        with(&|draft| draft.title = "x".repeat(201)),
        with(&|draft| draft.account_id = Some(tiktok)),
        with(&|draft| draft.account_id = Some(99)),
        with(&|draft| draft.counts = figures(None, Some(absurd), None)),
    ] {
        let refused = world.service.save_video(None, draft).await;
        assert!(matches!(refused, Err(CoreError::InvalidInput(_))));
    }
    let unknown_mod = draft(FIRST, &["a", "nope"]);
    let refused = world.service.save_video(None, unknown_mod).await;
    assert!(matches!(refused, Err(CoreError::ModNotFound(_))));
    assert!(
        world
            .service
            .social_overview()
            .await
            .unwrap()
            .videos
            .is_empty()
    );

    let elsewhere = with(&|draft| {
        draft.thumbnail_url = Some("https://example.com/x.jpg".to_owned());
    });
    assert_eq!(add(&world, elsewhere).await.thumbnail_url, None);
}

#[tokio::test]
async fn deleting_a_video_erases_its_figures() {
    let world = two_mods().await;
    let mut known = draft(FIRST, &["a"]);
    known.counts = figures(Some(100), None, None);
    let id = add(&world, known.clone()).await.id;
    world.service.delete_video(id).await.unwrap();
    assert!(
        world
            .service
            .mod_videos("a")
            .await
            .unwrap()
            .videos
            .is_empty()
    );

    assert_eq!(
        (world.rows("video_stats"), world.rows("video_mods")),
        (0, 0)
    );

    known.counts = VideoCounts::default();
    let again = add(&world, known).await;
    assert_eq!(again.figures.views, None);
}

#[tokio::test]
async fn lists_the_latest_publications_first_and_keeps_removed_mods() {
    let world = two_mods().await;
    for (id, published) in [
        (FIRST, None),
        (SECOND, Some("2026-01-01")),
        ("ccccccccccc", Some("2026-02-01")),
    ] {
        let mut video = draft(id, &["b"]);
        video.published_on = published.map(day);
        add(&world, video).await;
    }
    world.api.remote().mods.retain(|item| item.uid != "b");
    world.sync_at("2026-03-11T12:00:00Z").await;

    let listed = world.service.social_overview().await.unwrap().videos;
    let days: Vec<_> = listed.iter().map(|video| video.published_on).collect();
    assert_eq!(
        days,
        [Some(day("2026-02-01")), Some(day("2026-01-01")), None]
    );
    assert!(listed.iter().all(|video| video.mods[0].uid == "b"));
}
