//! Library of the channels, followed videos and their figures.

use super::support::{at, day};
use super::video_support::{FIRST, Studio, counts, link, remote_video};
use crate::domain::{
    CounterReading, CounterTotal, Platform, PreviousReading, VideoCounts, VideoDay, VideoFigures,
};
use crate::error::CoreError;

const NEXT_DAY: &str = "2026-03-11T12:00:00Z";

fn reading(value: u64, on: &str, previous: Option<(u64, &str)>) -> CounterReading {
    CounterReading {
        value,
        day: day(on),
        previous: previous.map(|(value, on)| PreviousReading {
            value,
            day: day(on),
        }),
    }
}

fn total(value: Option<u64>, unknown: u32) -> CounterTotal {
    CounterTotal { value, unknown }
}

#[tokio::test]
async fn the_library_holds_every_video_and_only_followed_ones_have_figures() {
    let studio = Studio::new().await;
    studio.youtube().get("v2").published_at = at("2026-03-02T12:00:00Z");
    assert!(studio.follow("v1", &["b", "a"]).await, "it is a new one");
    studio.read_at(FIRST).await;

    let library = studio.library().await;
    let titles: Vec<_> = library.iter().map(|it| &it.reference.title).collect();
    assert_eq!(titles, ["Video v2", "Video v1"], "latest first");
    let [other, followed] = library.as_slice() else {
        panic!("{library:?}");
    };
    assert_eq!(
        (other.followed, other.figures),
        (false, VideoFigures::default())
    );
    assert!(followed.followed);
    assert_eq!(
        followed.figures.views,
        Some(reading(1_000, "2026-03-10", None))
    );
    let mods: Vec<_> = followed.mods.iter().map(|it| it.uid.as_str()).collect();
    assert_eq!(mods, ["a", "b"]);

    let overview = studio.overview().await;
    assert_eq!(overview.videos, std::slice::from_ref(followed));
    assert_eq!(overview.not_followed, 1);
    assert!(!studio.follow("v1", &["a"]).await, "already followed");
    assert_eq!(studio.video("v1").await.mods.len(), 1, "replaced");
}

#[tokio::test]
async fn a_reading_refreshes_the_library_and_drops_what_the_author_removed() {
    let studio = Studio::new().await;
    studio.follow("v1", &["a"]).await;
    studio.read_at(FIRST).await;
    studio.see(NEXT_DAY, "v1", counts(1_000, 11, 1)).await;
    let id = studio.id("v1").await;
    for table in ["video_stats", "video_mods", "activity"] {
        assert!(studio.world.rows(table) > 0, "{table}");
    }

    {
        let mut youtube = studio.youtube();
        youtube.videos = vec![remote_video("v2", counts(1, 1, 1))];
        youtube.get("v2").url = "https://youtu.be/v2".to_owned();
        youtube.videos.push(remote_video("v3", counts(0, 0, 0)));
    }
    studio.read_at("2026-03-11T13:00:00Z").await;
    studio.read_at("2026-03-17T23:00:00Z").await;
    assert_eq!(
        studio.library().await.len(),
        3,
        "its history is not lost yet"
    );
    assert_eq!(studio.world.rows("video_stats"), 2);
    studio.read_at("2026-03-18T00:00:00Z").await;
    let library = studio.library().await;
    let urls: Vec<_> = library.iter().map(|it| it.reference.url.as_str()).collect();
    assert_eq!(
        urls,
        ["https://www.youtube.com/watch?v=v3", "https://youtu.be/v2"]
    );
    for table in ["video_stats", "video_mods"] {
        assert_eq!(studio.world.rows(table), 0, "{table}");
    }
    let gone = studio.world.service.video_history(id).await;
    assert!(matches!(gone, Err(CoreError::InvalidInput(_))));
}

#[tokio::test]
async fn a_video_listed_again_keeps_its_history_and_a_full_delay() {
    let studio = Studio::new().await;
    studio.follow("v1", &["a"]).await;
    studio.read_at(FIRST).await;
    let listed = studio.youtube().videos.clone();
    for (missing, back) in [
        ("2026-03-11T12:00:00Z", "2026-03-17T12:00:00Z"),
        ("2026-03-18T12:00:00Z", "2026-03-24T12:00:00Z"),
    ] {
        studio.youtube().videos.clear();
        studio.read_at(missing).await;
        studio.youtube().videos.clone_from(&listed);
        studio.read_at(back).await;
        assert_eq!(studio.video("v1").await.mods.len(), 1);
    }
}

#[tokio::test]
async fn a_video_that_was_not_followed_leaves_the_library_at_once() {
    let studio = Studio::new().await;
    studio.youtube().videos.clear();
    studio.read_at(FIRST).await;
    assert!(studio.library().await.is_empty());
}

#[tokio::test]
async fn figures_are_awaited_until_the_first_reading() {
    let studio = Studio::new().await;
    let awaits = || async { studio.world.service.awaits_figures().await.unwrap() };
    assert!(!awaits().await);
    studio.follow("v1", &[]).await;
    assert!(awaits().await);
    studio.read_at(FIRST).await;
    assert!(!awaits().await);
}

#[tokio::test]
async fn each_counter_is_next_to_its_last_known_value_of_an_earlier_day() {
    let studio = Studio::new().await;
    studio.follow("v1", &[]).await;
    let hidden_likes = VideoCounts {
        likes: None,
        ..counts(1_200, 0, 4)
    };
    studio.see(FIRST, "v1", counts(1_000, 10, 1)).await;
    studio.see(NEXT_DAY, "v1", counts(1_100, 11, 3)).await;
    studio
        .see("2026-03-11T18:00:00Z", "v1", counts(1_150, 12, 3))
        .await;
    studio.see("2026-03-14T12:00:00Z", "v1", hidden_likes).await;
    let hidden = studio.video("v1").await.figures;
    assert_eq!(
        hidden.likes, None,
        "unknown is not the former value, nor zero"
    );
    assert_eq!(
        hidden.views,
        Some(reading(1_200, "2026-03-14", Some((1_150, "2026-03-11"))))
    );

    studio
        .see("2026-03-15T12:00:00Z", "v1", counts(1_200, 9, 4))
        .await;
    let shown = studio.video("v1").await.figures;
    assert_eq!(
        shown.likes,
        Some(reading(9, "2026-03-15", Some((12, "2026-03-11"))))
    );
    assert_eq!(
        shown.views,
        Some(reading(1_200, "2026-03-15", Some((1_200, "2026-03-14"))))
    );
}

#[tokio::test]
async fn totals_are_kept_apart_by_platform_and_count_what_is_unknown() {
    let studio = Studio::new().await;
    let no_likes = VideoCounts {
        likes: None,
        ..counts(500, 0, 5)
    };
    let tiktok = studio.connections.on(Platform::Tiktok);
    tiktok.remote().videos = vec![remote_video("t1", counts(7, 7, 7))];
    studio.connect(Platform::Tiktok).await;
    studio.youtube().get("v2").counts = no_likes;
    for (video, mods) in [("v1", vec!["a", "b"]), ("v2", vec!["a"]), ("t1", vec!["b"])] {
        studio.follow(video, &mods).await;
    }
    let unread = studio.overview().await.totals;
    assert_eq!(unread[0].views, total(None, 2));

    studio.read_at(FIRST).await;
    studio.read(Platform::Tiktok).await.unwrap();
    let totals = studio.overview().await.totals;
    let platforms: Vec<_> = totals.iter().map(|it| (it.platform, it.videos)).collect();
    assert_eq!(platforms, [(Platform::Youtube, 2), (Platform::Tiktok, 1)]);
    assert_eq!(
        totals[0].views,
        total(Some(1_500), 0),
        "once, whatever the mods"
    );
    assert_eq!(totals[0].likes, total(Some(10), 1));
    assert_eq!(totals[1].comments, total(Some(7), 0));

    let of_b = studio.world.service.mod_videos("b").await.unwrap();
    assert_eq!(of_b.videos.len(), 2);
    assert_eq!(of_b.totals[0].views, total(Some(1_000), 0));
    let nobody = studio.world.service.mod_videos("z").await;
    assert!(matches!(nobody, Err(CoreError::ModNotFound(_))));
}

#[tokio::test]
async fn following_is_all_or_nothing() {
    let studio = Studio::new().await;
    let id = studio.id("v1").await;
    let service = &studio.world.service;
    let unknown_mod = vec![link(id, &["a"]), link(studio.id("v2").await, &["z"])];
    let refused = service.follow_videos(unknown_mod).await;
    assert!(matches!(refused, Err(CoreError::ModNotFound(_))));
    let unknown_video = vec![link(id, &["a"]), link(99, &[])];
    let refused = service.follow_videos(unknown_video).await;
    assert!(matches!(refused, Err(CoreError::InvalidInput(_))));
    assert_eq!(studio.overview().await.not_followed, 2);

    studio.follow("v1", &["a", "a"]).await;
    let refused = service.unfollow_videos(vec![id, 99]).await;
    assert!(matches!(refused, Err(CoreError::InvalidInput(_))));
    assert_eq!(studio.overview().await.not_followed, 1);
}

#[tokio::test]
async fn no_longer_following_erases_the_figures_and_the_mods() {
    let studio = Studio::new().await;
    studio.youtube().gain("v1", "2026-03-08", 40);
    studio.follow("v1", &["a"]).await;
    studio.read_at(FIRST).await;
    studio.see(NEXT_DAY, "v1", counts(1_000, 12, 1)).await;
    let id = studio.id("v1").await;
    studio
        .world
        .service
        .unfollow_videos(vec![id])
        .await
        .unwrap();

    let video = studio.video("v1").await;
    assert_eq!((video.reference.id, video.followed), (id, false));
    assert!(video.mods.is_empty());
    for table in ["video_stats", "video_gains", "video_mods"] {
        assert_eq!(studio.world.rows(table), 0, "{table}");
    }
    let history = studio.world.service.video_history(id).await.unwrap();
    assert!(history.days.is_empty());
    let quoted = crate::domain::ActivityFilter::Videos;
    assert!(studio.world.feed(quoted).await.is_empty());

    // Followed again, it starts afresh: silent, with all its past asked again.
    studio.youtube().gains_requests.clear();
    studio.follow("v1", &[]).await;
    let outcome = studio.see(NEXT_DAY, "v1", counts(9_000, 99, 9)).await;
    assert!(outcome.notices.is_empty());
    assert_eq!(studio.youtube().gains_requests[0].1, day("2026-02-28"));
}

#[tokio::test]
async fn a_history_has_the_days_with_a_figure_only() {
    let studio = Studio::new().await;
    studio.youtube().gain("v1", "2026-03-05", 300);
    studio.youtube().gain("v1", "2026-03-10", 0);
    studio.follow("v1", &[]).await;
    studio.see(FIRST, "v1", counts(1_000, 10, 1)).await;
    studio
        .see("2026-03-12T12:00:00Z", "v1", VideoCounts::default())
        .await;
    studio
        .see("2026-03-13T12:00:00Z", "v1", counts(1_100, 10, 1))
        .await;
    let gained = |views| {
        Some(VideoCounts {
            views: Some(views),
            ..VideoCounts::default()
        })
    };
    let on = |text, totals, gained| VideoDay {
        day: day(text),
        totals,
        gained,
    };
    let id = studio.id("v1").await;
    let history = studio.world.service.video_history(id).await.unwrap();
    assert_eq!(
        history.days,
        [
            on("2026-03-05", VideoCounts::default(), gained(300)),
            on("2026-03-10", counts(1_000, 10, 1), gained(0)),
            on("2026-03-13", counts(1_100, 10, 1), None),
        ]
    );
    assert_eq!(history.video, studio.video("v1").await);
}

#[tokio::test]
async fn suggests_mods_until_the_video_is_linked() {
    let studio = Studio::new().await;
    studio.world.api.remote().get("b").name = "Quiet Doors".to_owned();
    studio.world.api.remote().get("b").mod_id = 77;
    studio.world.sync_at(FIRST).await;
    let link = "http://nexusmods.com/somegame/mods/1/?tab=files";
    studio.youtube().get("v1").description = format!("Mod: {link}");
    studio.read_at(FIRST).await;
    let suggested = async |external_id| -> Vec<String> {
        let mods = studio.video(external_id).await.suggested_mods;
        mods.into_iter().map(|it| it.uid).collect()
    };
    assert_eq!(suggested("v1").await, ["a"]);
    assert_eq!(suggested("v2").await, [""; 0]);
    assert!(
        !studio.video("v1").await.followed,
        "never applied by itself"
    );

    studio.youtube().get("v1").description = String::new();
    studio.read_at(FIRST).await;
    assert_eq!(suggested("v1").await, [""; 0]);
    studio.youtube().get("v1").description = link.to_owned();
    studio.read_at(FIRST).await;
    studio.follow("v1", &["b"]).await;
    assert_eq!(suggested("v1").await, [""; 0], "it is linked");

    studio.follow("v1", &[]).await;
    studio.world.api.remote().mods.retain(|it| it.uid != "a");
    studio.world.sync_at(FIRST).await;
    assert_eq!(suggested("v1").await, [""; 0], "no longer tracked");
}
