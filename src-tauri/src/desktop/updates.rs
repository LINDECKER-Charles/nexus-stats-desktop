//! The UI may accept a published version, but cannot supply a URL, key or installer.
use std::time::Duration;

use reqwest::{Url, redirect::Policy};
use semver::Version;
use tauri::utils::{config::BundleType, platform::bundle_type};
use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Config, Update, UpdaterExt};
use tokio::sync::Mutex;

const RELEASES: &str = "https://github.com/LINDECKER-Charles/nexus-stats-desktop/releases/";
const CHECK_TIMEOUT: Duration = Duration::from_secs(15);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_mins(10);

/// Its presence also means that the updater plugin successfully registered its own state.
#[derive(Default)]
struct Updates(Mutex<()>);

pub fn setup(app: &AppHandle) {
    if super::startup::is_test_version(app) || !configured(app.config().plugins.0.get("updater")) {
        return;
    }
    let plugin = tauri_plugin_updater::Builder::new().build();
    if app.plugin(plugin).is_ok() {
        app.manage(Updates::default());
    } else {
        log::warn!("the application updater is unavailable");
    }
}

fn configured(value: Option<&serde_json::Value>) -> bool {
    let Some(config) = value.and_then(|v| serde_json::from_value::<Config>(v.clone()).ok()) else {
        return false;
    };
    config.require_signed_version
        && !config.pubkey.trim().is_empty()
        && !config.allow_downgrades
        && !config.dangerous_insecure_transport_protocol
        && !config.dangerous_accept_invalid_certs
        && !config.dangerous_accept_invalid_hostnames
        && matches!(config.endpoints.as_slice(), [url] if url.as_str() == format!("{RELEASES}latest/download/latest.json"))
}

#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<Option<String>, ()> {
    let state = app.try_state::<Updates>().ok_or(())?;
    let _guard = state.0.try_lock().map_err(|_| ())?;
    Ok(candidate(&app, None).await?.map(|update| update.version))
}

#[tauri::command]
pub async fn update_install(app: AppHandle, version: String) -> Result<(), ()> {
    let state = app.try_state::<Updates>().ok_or(())?;
    let _guard = state.0.try_lock().map_err(|_| ())?;
    // The release may have changed since the user saw the button.
    let mut update = candidate(&app, Some(&version)).await?.ok_or(())?;
    update.timeout = Some(DOWNLOAD_TIMEOUT);
    // The plugin authenticates both the bytes and the version in the signed comment.
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(|_| ())?;
    // On Windows the NSIS installer takes over and restarts the application itself.
    #[cfg(not(windows))]
    app.request_restart();
    Ok(())
}

async fn candidate(app: &AppHandle, expected: Option<&str>) -> Result<Option<Update>, ()> {
    let current = &app.package_info().version;
    if expected.is_some_and(|version| !newer(current, version)) {
        return Err(());
    }
    let updater = app
        .updater_builder()
        .timeout(CHECK_TIMEOUT)
        .configure_client(|client| client.https_only(true).redirect(github_redirects()))
        .build()
        .map_err(|_| ())?;
    let Some(update) = updater.check().await.map_err(|_| ())? else {
        return Ok(None);
    };
    let valid = newer(current, &update.version)
        && expected.is_none_or(|version| update.version == version)
        && !update.signature.trim().is_empty()
        && official_asset(
            &update.download_url,
            &update.version,
            bundle_type().as_ref(),
        );
    valid.then_some(Some(update)).ok_or(())
}

fn newer(current: &Version, version: &str) -> bool {
    Version::parse(version).is_ok_and(|next| {
        next.pre.is_empty() && next.build.is_empty() && next.cmp_precedence(current).is_gt()
    })
}

fn official_asset(url: &Url, version: &str, bundle: Option<&BundleType>) -> bool {
    let prefix = format!("{RELEASES}download/v{version}/");
    let Some(asset) = url.as_str().strip_prefix(&prefix) else {
        return false;
    };
    let suffix = match bundle {
        Some(BundleType::Nsis) => ".exe",
        Some(BundleType::App) => ".app.tar.gz",
        Some(BundleType::Deb) => ".deb",
        Some(BundleType::Rpm) => ".rpm",
        Some(BundleType::AppImage) => ".AppImage",
        None if cfg!(windows) => ".exe",
        None if cfg!(target_os = "linux") => ".AppImage",
        _ => return false,
    };
    asset.len() > suffix.len()
        && asset.ends_with(suffix)
        && asset
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-' | b'.'))
}

fn github_redirects() -> Policy {
    Policy::custom(|attempt| {
        if attempt.previous().len() <= 5 && allowed_redirect(attempt.url()) {
            attempt.follow()
        } else {
            attempt.stop()
        }
    })
}

fn allowed_redirect(url: &Url) -> bool {
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && (url.as_str().starts_with(RELEASES)
            || matches!(
                url.host_str(),
                Some("release-assets.githubusercontent.com" | "objects.githubusercontent.com")
            ))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
