use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::Duration;

use image::{ImageFormat, ImageReader, Limits};
use nexus_stats_core::domain::{Platform, VideoRef};
use reqwest::{Client, Url};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager};

use super::Message;

const MAX_BYTES: usize = 2 * 1024 * 1024;

pub(super) fn queue(ticket: super::Ticket, app: AppHandle, message: Message, video: VideoRef) {
    tauri::async_runtime::spawn(async move {
        let bytes = match video.thumbnail_url.as_deref() {
            Some(url) => download(url, video.platform).await,
            None => None,
        };
        let fallback = app.clone();
        let guard = ticket.clone();
        let original = message.clone();
        let result = tauri::async_runtime::spawn_blocking(move || {
            let folder = app.path().app_cache_dir().ok()?.join("video-notices");
            std::fs::create_dir_all(&folder).ok()?;
            let logo = save(&folder, &logos::draw(video.platform))?;
            let picture = bytes
                .and_then(|data| thumbnail(&data))
                .and_then(|png| save(&folder, &png));
            display(&app, &message, &logo, picture.as_deref(), &guard)
        })
        .await;
        if !matches!(result, Ok(Some(()))) {
            super::send_alert(&fallback, &original, &ticket);
        }
    });
}

fn allowed(url: &Url, platform: Platform) -> bool {
    if url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return false;
    }
    let host = url.host_str().unwrap_or_default();
    match platform {
        Platform::Youtube => host == "i.ytimg.com",
        Platform::Tiktok => [".tiktokcdn.com", ".tiktokcdn-us.com", ".tiktokcdn-eu.com"]
            .iter()
            .any(|suffix| host.ends_with(suffix)),
        Platform::Instagram => false,
    }
}

async fn download(raw: &str, platform: Platform) -> Option<Vec<u8>> {
    let url = Url::parse(raw).ok()?;
    if !allowed(&url, platform) {
        return None;
    }
    let client = Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(5))
        .build()
        .ok()?;
    let mut response = client.get(url).send().await.ok()?;
    if !response.status().is_success()
        || response
            .content_length()
            .is_some_and(|size| size > MAX_BYTES as u64)
    {
        return None;
    }
    let mut data = Vec::new();
    while let Some(chunk) = response.chunk().await.ok()? {
        if data.len() + chunk.len() > MAX_BYTES {
            return None;
        }
        data.extend_from_slice(&chunk);
    }
    Some(data)
}

fn thumbnail(data: &[u8]) -> Option<Vec<u8>> {
    let mut reader = ImageReader::new(Cursor::new(data))
        .with_guessed_format()
        .ok()?;
    if !matches!(
        reader.format(),
        Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP)
    ) {
        return None;
    }
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(48 * 1024 * 1024);
    reader.limits(limits);
    let image = reader.decode().ok()?.thumbnail(640, 360);
    let mut output = Cursor::new(Vec::new());
    image.write_to(&mut output, ImageFormat::Png).ok()?;
    Some(output.into_inner())
}

fn save(folder: &Path, bytes: &[u8]) -> Option<PathBuf> {
    use std::fmt::Write;
    let mut hash = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        let _ = write!(hash, "{byte:02x}");
    }
    let target = folder.join(format!("{hash}.png"));
    std::fs::write(&target, bytes).ok()?;
    Some(target)
}

#[cfg(windows)]
fn display(
    app: &AppHandle,
    message: &Message,
    logo: &Path,
    picture: Option<&Path>,
    _ticket: &super::Ticket,
) -> Option<()> {
    use tauri_winrt_notification::{IconCrop, Toast};
    let id = if tauri::is_dev() {
        Toast::POWERSHELL_APP_ID
    } else {
        &app.config().identifier
    };
    let mut toast = Toast::new(id)
        .title(&message.title)
        .text1(&message.body)
        .icon(logo, IconCrop::Square, "");
    if let Some(path) = picture {
        toast = toast.image(path, "");
    }
    toast.show().ok()
}

#[cfg(target_os = "linux")]
fn display(
    app: &AppHandle,
    message: &Message,
    logo: &Path,
    picture: Option<&Path>,
    ticket: &super::Ticket,
) -> Option<()> {
    let mut notification = notify_rust::Notification::new();
    notification
        .appname(&app.package_info().name)
        .summary(&message.title)
        .body(&super::plain(&message.body))
        .icon(logo.to_str()?);
    if let Some(path) = picture {
        notification.image_path(path.to_str()?);
    }
    super::linux::publish(ticket, &notification).ok()
}

mod logos;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restricts_hosts_by_platform() {
        for host in [
            "https://i.ytimg.com.evil.example/a",
            "http://i.ytimg.com/a",
            "https://i.ytimg.com:777/a",
            "https://i.ytimg.com@example.org/a",
            "https://eviltiktokcdn.com/a",
        ] {
            let url = Url::parse(host).unwrap_or_else(|_| unreachable!());
            assert!(!allowed(&url, Platform::Youtube));
            assert!(!allowed(&url, Platform::Tiktok));
        }
        for (url, platform) in [
            ("https://i.ytimg.com/a", Platform::Youtube),
            ("https://v.tiktokcdn-us.com/a", Platform::Tiktok),
        ] {
            assert!(Url::parse(url).is_ok_and(|url| allowed(&url, platform)));
        }
    }
    #[test]
    fn rejects_broken_images_and_roundtrips_logos() {
        assert!(thumbnail(b"bad data").is_none());
        for platform in [Platform::Youtube, Platform::Tiktok, Platform::Instagram] {
            let bytes = logos::draw(platform);
            assert!(thumbnail(&bytes).is_some());
        }
    }
}
