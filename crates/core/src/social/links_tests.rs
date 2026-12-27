use super::links::{account, thumbnail, video};
use crate::domain::Platform;
use crate::error::CoreError;

const CHANNEL: &str = "UCabcdefghijklmnopqrstuv";

#[test]
fn every_form_of_a_link_is_the_same_video() {
    let youtube = "https://www.youtube.com/watch?v=a-b_C123456";
    let tiktok = "https://www.tiktok.com/@some.author/video/7300000000000000001";
    let reel = "https://www.instagram.com/reel/Cx-1_yZ/";
    let post = "https://www.instagram.com/p/Cx-1_yZ/";
    let cases = [
        ("https://www.youtube.com/watch?v=a-b_C123456", youtube),
        (
            "  http://youtube.com/watch?t=12&v=a-b_C123456&list=x  ",
            youtube,
        ),
        ("m.youtube.com/watch?v=a-b_C123456#comments", youtube),
        ("https://youtu.be/a-b_C123456?si=tracking", youtube),
        ("https://www.youtube.com/shorts/a-b_C123456", youtube),
        (
            "https://www.youtube.com/live/a-b_C123456?feature=share",
            youtube,
        ),
        (
            "https://www.tiktok.com/@Some.Author/video/7300000000000000001?is_from_webapp=1",
            tiktok,
        ),
        (
            "m.tiktok.com/@some.author/video/7300000000000000001/",
            tiktok,
        ),
        (
            "https://www.instagram.com/reel/Cx-1_yZ/?igsh=tracking",
            reel,
        ),
        ("instagram.com/reels/Cx-1_yZ", reel),
        ("https://www.instagram.com/some.author/reel/Cx-1_yZ/", reel),
        ("https://www.instagram.com/p/Cx-1_yZ/?img_index=1", post),
        ("https://www.instagram.com/some.author/p/Cx-1_yZ/", post),
    ];
    for (link, expected) in cases {
        assert_eq!(video(link).unwrap().url, expected, "{link}");
    }
    let (reel, post) = (video(reel).unwrap(), video(post).unwrap());
    assert_eq!((reel.platform, reel.id), (post.platform, post.id));
}

#[test]
fn every_form_of_a_link_is_the_same_account() {
    let cases = [
        (
            "https://www.youtube.com/@SomeAuthor",
            Platform::Youtube,
            "SomeAuthor",
            "https://www.youtube.com/@someauthor",
        ),
        (
            "youtube.com/@SomeAuthor/shorts?view=0",
            Platform::Youtube,
            "SomeAuthor",
            "https://www.youtube.com/@someauthor",
        ),
        (
            "https://www.youtube.com/@%C3%89t%C3%A9",
            Platform::Youtube,
            "Été",
            "https://www.youtube.com/@%C3%A9t%C3%A9",
        ),
        (
            "https://www.tiktok.com/@some.author?lang=fr",
            Platform::Tiktok,
            "some.author",
            "https://www.tiktok.com/@some.author",
        ),
        (
            "https://www.instagram.com/Some_Author/",
            Platform::Instagram,
            "Some_Author",
            "https://www.instagram.com/some_author/",
        ),
        (
            "instagram.com/some_author/reels/",
            Platform::Instagram,
            "some_author",
            "https://www.instagram.com/some_author/",
        ),
    ];
    for (link, platform, name, url) in cases {
        let found = account(link).unwrap();
        assert_eq!(
            (found.platform, found.name.as_str(), found.url.as_str()),
            (platform, name, url),
            "{link}"
        );
    }
    let channel = account(&format!("https://m.youtube.com/channel/{CHANNEL}/videos")).unwrap();
    assert_eq!(
        channel.url,
        format!("https://www.youtube.com/channel/{CHANNEL}")
    );
}

#[test]
fn names_of_accounts_exist_in_every_script() {
    for handle in [
        "ช่างภาพ",
        "ผู้เล่น",
        "हिन्दी",
        "İzmir",
        "名前",
        "e\u{301}te\u{301}",
        "l·l",
    ] {
        let found = account(&format!("https://www.youtube.com/@{handle}")).unwrap();
        assert_eq!(found.name, handle);
        let again = account(&found.url).unwrap();
        assert_eq!(
            again.url, found.url,
            "{handle}: a stored link is still a link"
        );
    }
    let composed = account("youtube.com/@\u{e9}t\u{e9}").unwrap();
    let decomposed = account("youtube.com/@e\u{301}te\u{301}").unwrap();
    assert_eq!(composed.url, decomposed.url);
}

#[test]
fn a_tiktok_video_can_come_without_its_author() {
    let link = "https://www.tiktok.com/@/video/7300000000000000001";
    let found = video(&format!("{link}?_r=1&_t=tracking")).unwrap();
    assert_eq!(
        (found.id.as_str(), found.url.as_str()),
        ("7300000000000000001", link)
    );
    assert_eq!(video(&found.url).unwrap(), found);
    assert!(account("https://www.tiktok.com/@").is_err());
}

#[test]
fn short_links_ask_for_the_full_one() {
    for link in [
        "https://vm.tiktok.com/ZMabcdef/",
        "vt.tiktok.com/ZSabcdef",
        "https://www.tiktok.com/t/ZTabcdef/",
        "https://www.instagram.com/share/reel/abcdef",
    ] {
        assert!(matches!(video(link), Err(CoreError::ShortLink)), "{link}");
        assert!(matches!(account(link), Err(CoreError::ShortLink)), "{link}");
    }
}

#[test]
fn refuses_what_is_not_a_page_of_the_platforms() {
    for link in [
        "",
        "some words",
        "a-b_C123456",
        "https://example.com/watch?v=a-b_C123456",
        "https://youtube.com.example.com/watch?v=a-b_C123456",
        "https://notyoutube.com/watch?v=a-b_C123456",
        "https://youtube.com@example.com/watch?v=a-b_C123456",
        "https://someone:secret@youtube.com/watch?v=a-b_C123456",
        "https://youtube.com:8080/watch?v=a-b_C123456",
        "ftp://youtube.com/watch?v=a-b_C123456",
        "javascript:alert(1)",
        "file:///C:/youtube.com",
        "https://www.youtube.com/",
        "https://www.youtube.com/watch",
        "https://www.youtube.com/watch?v=short",
        "https://www.youtube.com/watch?v=a-b_C12345%22",
        "https://www.youtube.com/playlist?list=PLabcdef",
        "https://www.youtube.com/channel/UCshort",
        "https://www.youtube.com/@",
        "https://www.youtube.com/@a%2F..%2Fb",
        "https://www.youtube.com/@%FF",
        "https://www.tiktok.com/some.author",
        "https://www.tiktok.com/@some.author/video/not-a-number",
        "https://www.tiktok.com/@some.author/photo/7300000000000000001",
        "https://www.instagram.com/explore/",
        "https://www.instagram.com/reel/",
        "https://www.instagram.com/stories/some.author/123/",
        "https://www.instagram.com/some author/",
    ] {
        assert!(
            matches!(video(link), Err(CoreError::UnsupportedLink(_))),
            "{link}"
        );
        assert!(
            matches!(account(link), Err(CoreError::UnsupportedLink(_))),
            "{link}"
        );
    }
    let too_long = format!("https://youtu.be/a-b_C123456?x={}", "x".repeat(2_000));
    assert!(matches!(
        video(&too_long),
        Err(CoreError::UnsupportedLink(_))
    ));
}

#[test]
fn a_video_and_an_account_are_not_mistaken_for_each_other() {
    let author = "https://www.youtube.com/@some";
    let published = "https://youtu.be/a-b_C123456";
    assert!(matches!(video(author), Err(CoreError::UnsupportedLink(_))));
    assert!(matches!(
        account(published),
        Err(CoreError::UnsupportedLink(_))
    ));
}

#[test]
fn only_keeps_the_pictures_that_can_be_displayed() {
    let picture = "https://i.ytimg.com/vi/a-b_C123456/hqdefault.jpg";
    assert_eq!(thumbnail(picture).as_deref(), Some(picture));
    for address in [
        "",
        "http://i.ytimg.com/vi/x/hqdefault.jpg",
        "https://i.ytimg.com:8080/vi/x/hqdefault.jpg",
        "https://someone@i.ytimg.com/vi/x/hqdefault.jpg",
        "https://i.ytimg.com.example.com/x.jpg",
        "https://example.com/i.ytimg.com/x.jpg",
        "data:image/png;base64,AAAA",
    ] {
        assert_eq!(thumbnail(address), None, "{address}");
    }
}
