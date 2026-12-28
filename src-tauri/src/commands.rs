//! IPC surface. Commands only translate between the UI and `Profiles`; see
//! `src/app/core/ipc/nexus-stats-api.ts` for the documented contract.

mod platforms;
mod posts;
mod videos;

use std::sync::Arc;

use jiff::civil::Date;
use nexus_stats_core::domain::{
    Account, ActivityFilter, ActivityPage, AlertRule, AlertRuleDraft, Analytics, AnalyticsQuery,
    Bootstrap, DailySummary, Dashboard, FormFactor, ModDetail, ModOverview, Profile, Settings,
    SyncReport,
};
use nexus_stats_core::error::{CoreError, IpcError};
use nexus_stats_core::{MAX_PROFILES, StatsService, SyncObserver};
use tauri::ipc::Invoke;
use tauri::{AppHandle, State};

use crate::notifications;
use crate::state::AppState;

type IpcResult<T> = Result<T, IpcError>;

/// Every command about statistics names its profile, instead of using the one on screen: an answer
/// or a change never lands under another one.
async fn service(state: &State<'_, AppState>, member_id: u32) -> IpcResult<Arc<StatsService>> {
    Ok(state.services()?.profiles.service(member_id).await?)
}

/// Tells the UI that what it shows of a profile is no longer up to date.
fn announce(state: &State<'_, AppState>, member_id: u32) -> IpcResult<()> {
    state.services()?.announcer.data_changed(member_id);
    Ok(())
}

pub fn handler() -> impl Fn(Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        #[cfg(desktop)]
        crate::desktop::updates::update_check,
        #[cfg(desktop)]
        crate::desktop::updates::update_install,
        crate::cloud::cloud_status,
        crate::cloud::cloud_portal,
        crate::cloud::cloud_pair,
        crate::cloud::cloud_disconnect,
        bootstrap,
        find_account,
        profiles,
        add_profile,
        activate_profile,
        remove_profile,
        dashboard,
        daily_summary,
        mods,
        mod_detail,
        analytics,
        activity,
        mark_activity_read,
        alert_rules,
        save_alert_rule,
        delete_alert_rule,
        update_settings,
        send_test_notification,
        sync_now,
        videos::videos,
        videos::video_library,
        videos::follow_videos,
        videos::unfollow_videos,
        videos::video_history,
        videos::mod_videos,
        videos::read_videos,
        platforms::platform_access,
        platforms::connect_platform,
        platforms::cancel_connection,
        platforms::disconnect_platform,
        posts::record_mod_posts,
    ]
}

#[tauri::command]
async fn bootstrap(app: AppHandle, state: State<'_, AppState>) -> IpcResult<Bootstrap> {
    let services = state.services()?;
    Ok(Bootstrap {
        app_version: app.package_info().version.to_string(),
        form_factor: if cfg!(mobile) {
            FormFactor::Mobile
        } else {
            FormFactor::Desktop
        },
        profiles: services.profile_list().await,
        profile_limit: u32::try_from(MAX_PROFILES).unwrap_or(u32::MAX),
        settings: services.profiles.settings(),
    })
}

#[tauri::command]
async fn find_account(state: State<'_, AppState>, query: String) -> IpcResult<Account> {
    Ok(state.services()?.sync.find_account(&query).await?)
}

/// Follows an account and shows it. The first synchronisation goes on after the answer: it may last,
/// or fail without cancelling the addition. Its status is published, and the scheduler retries.
#[tauri::command]
async fn add_profile(state: State<'_, AppState>, member_id: u32) -> IpcResult<Vec<Profile>> {
    let services = state.services()?;
    let is_new = !services.profiles.members().contains(&member_id);
    services.sync.add(member_id).await?;
    let profiles = services.profile_list().await;
    if is_new {
        services.sync.start(member_id);
    }
    Ok(profiles)
}

#[tauri::command]
async fn activate_profile(state: State<'_, AppState>, member_id: u32) -> IpcResult<Vec<Profile>> {
    let services = state.services()?;
    services.profiles.activate(member_id).await?;
    Ok(services.profile_list().await)
}

#[tauri::command]
async fn remove_profile(
    app: AppHandle,
    state: State<'_, AppState>,
    member_id: u32,
) -> IpcResult<Vec<Profile>> {
    let services = state.services()?;
    let accesses = services.videos.forget(member_id).await?;
    let removed = services.profiles.remove(member_id).await;
    if removed.is_ok() {
        #[cfg(any(target_os = "linux", all(desktop, test)))]
        crate::badges::removed(&app, member_id);
        services.sync.forget(member_id);
        services.videos.removed(member_id).await;
    }
    #[cfg(not(any(target_os = "linux", all(desktop, test))))]
    drop(app);
    services.videos.withdraw(accesses).await;
    removed?;
    Ok(services.profile_list().await)
}

#[tauri::command]
async fn profiles(state: State<'_, AppState>) -> IpcResult<Vec<Profile>> {
    Ok(state.services()?.profile_list().await)
}

#[tauri::command]
async fn dashboard(state: State<'_, AppState>, member_id: u32) -> IpcResult<Dashboard> {
    Ok(service(&state, member_id).await?.dashboard().await?)
}

#[tauri::command]
async fn daily_summary(
    state: State<'_, AppState>,
    member_id: u32,
    day: Date,
) -> IpcResult<DailySummary> {
    Ok(service(&state, member_id).await?.daily_summary(day).await?)
}

#[tauri::command]
async fn mods(state: State<'_, AppState>, member_id: u32) -> IpcResult<Vec<ModOverview>> {
    Ok(service(&state, member_id).await?.mods().await?)
}

#[tauri::command]
async fn mod_detail(
    state: State<'_, AppState>,
    member_id: u32,
    uid: String,
) -> IpcResult<ModDetail> {
    Ok(service(&state, member_id).await?.mod_detail(&uid).await?)
}

#[tauri::command]
async fn analytics(
    state: State<'_, AppState>,
    member_id: u32,
    query: AnalyticsQuery,
) -> IpcResult<Analytics> {
    Ok(service(&state, member_id).await?.analytics(query).await?)
}

#[tauri::command]
async fn activity(
    state: State<'_, AppState>,
    member_id: u32,
    filter: ActivityFilter,
    cursor: Option<String>,
) -> IpcResult<ActivityPage> {
    Ok(service(&state, member_id)
        .await?
        .activity(filter, cursor)
        .await?)
}

#[tauri::command]
async fn mark_activity_read(state: State<'_, AppState>, member_id: u32) -> IpcResult<()> {
    service(&state, member_id)
        .await?
        .mark_activity_read()
        .await?;
    // The launcher and the UI both refresh from this single data-changed event.
    announce(&state, member_id)
}

#[tauri::command]
async fn alert_rules(state: State<'_, AppState>, member_id: u32) -> IpcResult<Vec<AlertRule>> {
    Ok(service(&state, member_id).await?.alert_rules().await?)
}

#[tauri::command]
async fn save_alert_rule(
    state: State<'_, AppState>,
    member_id: u32,
    id: Option<i64>,
    draft: AlertRuleDraft,
) -> IpcResult<AlertRule> {
    Ok(service(&state, member_id)
        .await?
        .save_alert_rule(id, draft)
        .await?)
}

#[tauri::command]
async fn delete_alert_rule(state: State<'_, AppState>, member_id: u32, id: i64) -> IpcResult<()> {
    Ok(service(&state, member_id)
        .await?
        .delete_alert_rule(id)
        .await?)
}

#[tauri::command]
async fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> IpcResult<Settings> {
    let services = state.services()?;
    let previous = services.profiles.settings();
    // First, so that a refusal by the system does not leave a setting that lies.
    #[cfg(desktop)]
    if previous.launch_at_startup != settings.launch_at_startup {
        crate::desktop::startup::set(&app, settings.launch_at_startup)
            .map_err(CoreError::System)?;
    }
    let saved = services.profiles.update_settings(settings).await?;

    if previous.sync_interval_minutes != saved.sync_interval_minutes {
        services.sync.reschedule();
        services.videos.reschedule();
    }
    // The library changes at once, not at the next reading.
    if previous.follow_unlisted_videos != saved.follow_unlisted_videos {
        for member_id in services.profiles.members() {
            services.videos.start(member_id);
        }
    }
    #[cfg(desktop)]
    crate::desktop::apply_settings(&app, &previous, &saved);
    #[cfg(mobile)]
    drop(app);
    Ok(saved)
}

#[tauri::command]
async fn send_test_notification(app: AppHandle, state: State<'_, AppState>) -> IpcResult<()> {
    let settings = state.services()?.profiles.settings();
    notifications::show_test(&app, &settings).map_err(|error| CoreError::System(error).to_ipc())
}

#[tauri::command]
async fn sync_now(state: State<'_, AppState>, member_id: u32) -> IpcResult<SyncReport> {
    Ok(state.services()?.sync.run(member_id).await?)
}
