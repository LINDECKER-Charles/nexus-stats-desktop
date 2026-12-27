//! What a pasted link leads to. Read from the link alone: no platform is ever contacted.

use icu_normalizer::ComposingNormalizerBorrowed;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use reqwest::Url;

use crate::domain::Platform;
use crate::error::{CoreError, CoreResult};

const MAX_LINK_CHARS: usize = 2_000;
const MAX_NAME_CHARS: usize = 60;
const YOUTUBE_VIDEO_CHARS: usize = 11;
const YOUTUBE_CHANNEL_CHARS: usize = 24;
const MAX_CODE_CHARS: usize = 64;
/// The only server of pictures that the content security policy adds to those of Nexus Mods.
const THUMBNAIL_HOST: &str = "i.ytimg.com";
/// First segments of Instagram addresses that are not the name of an account.
const INSTAGRAM_PAGES: [&str; 14] = [
    "about",
    "accounts",
    "api",
    "developer",
    "direct",
    "explore",
    "legal",
    "p",
    "press",
    "reel",
    "reels",
    "stories",
    "tv",
    "web",
];
/// Everything but the characters RFC 3986 leaves unreserved.
const PATH_SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoLink {
    pub platform: Platform,
    pub id: String,
    /// The same for every form of the link.
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountLink {
    pub platform: Platform,
    /// As written in the link.
    pub name: String,
    /// The same for every form of the link.
    pub url: String,
}

enum Link {
    Video(VideoLink),
    Account(AccountLink),
}

pub fn video(input: &str) -> CoreResult<VideoLink> {
    match parse(input)? {
        Link::Video(link) => Ok(link),
        Link::Account(_) => Err(unsupported("an account instead of a video")),
    }
}

pub fn account(input: &str) -> CoreResult<AccountLink> {
    match parse(input)? {
        Link::Account(link) => Ok(link),
        Link::Video(_) => Err(unsupported("a video instead of an account")),
    }
}

/// The address of a picture, provided that the interface is allowed to load it.
pub fn thumbnail(address: &str) -> Option<String> {
    let url = Url::parse(address).ok()?;
    let allowed = url.scheme() == "https"
        && url.host_str() == Some(THUMBNAIL_HOST)
        && url.port().is_none()
        && is_anonymous(&url);
    allowed.then(|| url.into())
}

fn parse(input: &str) -> CoreResult<Link> {
    let url = address(input)?;
    let host = url.host_str().unwrap_or_default();
    let site = host
        .strip_prefix("www.")
        .or_else(|| host.strip_prefix("m."))
        .unwrap_or(host);
    let segments = segments(&url)?;
    let segments: Vec<&str> = segments.iter().map(String::as_str).collect();
    let link = match (site, segments.as_slice()) {
        ("youtube.com", path) => youtube(&url, path),
        ("youtu.be", [id]) => youtube_video(id),
        ("vm.tiktok.com" | "vt.tiktok.com", _)
        | ("tiktok.com", ["t", ..])
        | ("instagram.com", ["share", ..]) => return Err(CoreError::ShortLink),
        ("tiktok.com", path) => tiktok(path),
        ("instagram.com", path) => instagram(path),
        _ => None,
    };
    link.ok_or_else(|| unsupported("neither a video nor an account"))
}

fn address(input: &str) -> CoreResult<Url> {
    let input = input.trim();
    if input.chars().count() > MAX_LINK_CHARS {
        return Err(unsupported("too long"));
    }
    let absolute = if input.contains("://") {
        input.to_owned()
    } else {
        format!("https://{input}")
    };
    Url::parse(&absolute)
        .ok()
        .filter(|url| matches!(url.scheme(), "http" | "https"))
        .filter(|url| url.port().is_none() && is_anonymous(url))
        .ok_or_else(|| unsupported("not the address of a page"))
}

fn segments(url: &Url) -> CoreResult<Vec<String>> {
    url.path_segments()
        .into_iter()
        .flatten()
        .filter(|segment| !segment.is_empty())
        .map(|segment| {
            percent_decode_str(segment)
                .decode_utf8()
                .map(String::from)
                .map_err(|_| unsupported("malformed address"))
        })
        .collect()
}

fn is_anonymous(url: &Url) -> bool {
    url.username().is_empty() && url.password().is_none()
}

fn youtube(url: &Url, path: &[&str]) -> Option<Link> {
    match path {
        ["watch"] => {
            let (_, id) = url.query_pairs().find(|(key, _)| key == "v")?;
            youtube_video(&id)
        }
        ["shorts" | "live", id] => youtube_video(id),
        // What follows is one of the tabs of the channel.
        ["channel", id, ..] => {
            let valid = id.len() == YOUTUBE_CHANNEL_CHARS && id.starts_with("UC") && is_code(id);
            valid.then(|| {
                account_link(
                    Platform::Youtube,
                    id,
                    format!("https://www.youtube.com/channel/{id}"),
                )
            })
        }
        [handle, ..] => {
            let handle = handle.strip_prefix('@').and_then(name)?;
            Some(account_link(
                Platform::Youtube,
                handle,
                format!("https://www.youtube.com/@{}", canonical(handle)),
            ))
        }
        [] => None,
    }
}

fn youtube_video(id: &str) -> Option<Link> {
    (id.len() == YOUTUBE_VIDEO_CHARS && is_code(id)).then(|| {
        video_link(
            Platform::Youtube,
            id,
            format!("https://www.youtube.com/watch?v={id}"),
        )
    })
}

fn tiktok(path: &[&str]) -> Option<Link> {
    let (author, rest) = path.split_first()?;
    let author = author.strip_prefix('@')?;
    // Short links lead to an address without the name of the author.
    let known = if author.is_empty() {
        String::new()
    } else {
        canonical(name(author)?)
    };
    let page = format!("https://www.tiktok.com/@{known}");
    match rest {
        [] if !known.is_empty() => Some(account_link(Platform::Tiktok, author, page)),
        ["video", id] if is_code(id) && id.bytes().all(|byte| byte.is_ascii_digit()) => Some(
            video_link(Platform::Tiktok, id, format!("{page}/video/{id}")),
        ),
        _ => None,
    }
}

fn instagram(path: &[&str]) -> Option<Link> {
    match path {
        ["reel" | "reels", code] | [_, "reel", code] => instagram_video("reel", code),
        ["p", code] | [_, "p", code] => instagram_video("p", code),
        [author] | [author, "reels" | "tagged"] => {
            let author = name(author)?;
            let known = canonical(author);
            (!INSTAGRAM_PAGES.contains(&known.as_str())).then(|| {
                account_link(
                    Platform::Instagram,
                    author,
                    format!("https://www.instagram.com/{known}/"),
                )
            })
        }
        _ => None,
    }
}

/// A post and a reel share their codes: whatever the form, it is the same publication.
fn instagram_video(kind: &str, code: &str) -> Option<Link> {
    is_code(code).then(|| {
        video_link(
            Platform::Instagram,
            code,
            format!("https://www.instagram.com/{kind}/{code}/"),
        )
    })
}

fn video_link(platform: Platform, id: &str, url: String) -> Link {
    Link::Video(VideoLink {
        platform,
        id: id.to_owned(),
        url,
    })
}

fn account_link(platform: Platform, name: &str, url: String) -> Link {
    Link::Account(AccountLink {
        platform,
        name: name.to_owned(),
        url,
    })
}

fn is_code(text: &str) -> bool {
    (1..=MAX_CODE_CHARS).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}

/// Names exist in every script, with marks that are not letters. Only what separates the parts of an
/// address is refused.
fn name(text: &str) -> Option<&str> {
    let is_allowed = |character: char| {
        if character.is_ascii() {
            character.is_ascii_alphanumeric() || "-_.".contains(character)
        } else {
            !character.is_control() && !character.is_whitespace()
        }
    };
    let valid =
        (1..=MAX_NAME_CHARS).contains(&text.chars().count()) && text.chars().all(is_allowed);
    valid.then_some(text)
}

/// The three platforms ignore the case of the names of accounts. An accent can also be written in two
/// ways that look the same.
fn canonical(name: &str) -> String {
    let lowercase = name.to_lowercase();
    let composed = ComposingNormalizerBorrowed::new_nfc().normalize(&lowercase);
    utf8_percent_encode(&composed, PATH_SEGMENT).to_string()
}

fn unsupported(reason: &str) -> CoreError {
    CoreError::UnsupportedLink(reason.to_owned())
}
