//! IPC surface. Commands only translate between the UI and `StatsService`; see
//! `src/app/core/ipc/nexus-stats-api.ts` for the documented contract.

use jiff::civil::Date;
use nexus_stats_core::domain::{
    Account, ActivityFilter, ActivityPage, AlertRule, AlertRuleDraft, Analytics, AnalyticsQuery,
    Bootstrap, DailySummary, Dashboard, FormFactor, ModDetail, ModOverview, Settings, SyncReport,
};
use nexus_stats_core::error::{CoreError, IpcError};
use tauri::ipc::Invoke;
use tauri::{AppHandle, State};

use crate::notifications;
use crate::state::AppState;

type IpcResult<T> = Result<T, IpcError>;

pub fn handler() -> impl Fn(Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        bootstrap,
        find_account,
        track_account,
        untrack_account,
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
        account: services.stats.account().await?,
        settings: services.settings.get(),
        sync: services.sync.status(),
    })
}

#[tauri::command]
async fn find_account(state: State<'_, AppState>, query: String) -> IpcResult<Account> {
    Ok(state.services()?.stats.find_account(&query).await?)
}

/// The first synchronisation may fail without cancelling the choice of the account: the failure is
/// published in the synchronisation status and the scheduler retries.
#[tauri::command]
async fn track_account(state: State<'_, AppState>, member_id: u32) -> IpcResult<Account> {
    let services = state.services()?;
    let account = services.stats.track_account(member_id).await?;
    if services.sync.run_first().await.is_err() {
        services.sync.notify_data_changed();
    }
    Ok(services.stats.account().await?.unwrap_or(account))
}

#[tauri::command]
async fn untrack_account(state: State<'_, AppState>) -> IpcResult<()> {
    let services = state.services()?;
    services.stats.untrack_account().await?;
    services.sync.reset().await;
    Ok(())
}

#[tauri::command]
async fn dashboard(state: State<'_, AppState>) -> IpcResult<Dashboard> {
    Ok(state.services()?.stats.dashboard().await?)
}

#[tauri::command]
async fn daily_summary(state: State<'_, AppState>, day: Date) -> IpcResult<DailySummary> {
    Ok(state.services()?.stats.daily_summary(day).await?)
}

#[tauri::command]
async fn mods(state: State<'_, AppState>) -> IpcResult<Vec<ModOverview>> {
    Ok(state.services()?.stats.mods().await?)
}

#[tauri::command]
async fn mod_detail(state: State<'_, AppState>, uid: String) -> IpcResult<ModDetail> {
    Ok(state.services()?.stats.mod_detail(&uid).await?)
}

#[tauri::command]
async fn analytics(state: State<'_, AppState>, query: AnalyticsQuery) -> IpcResult<Analytics> {
    Ok(state.services()?.stats.analytics(query).await?)
}

#[tauri::command]
async fn activity(
    state: State<'_, AppState>,
    filter: ActivityFilter,
    cursor: Option<String>,
) -> IpcResult<ActivityPage> {
    Ok(state.services()?.stats.activity(filter, cursor).await?)
}

#[tauri::command]
async fn mark_activity_read(state: State<'_, AppState>) -> IpcResult<()> {
    let services = state.services()?;
    services.stats.mark_activity_read().await?;
    services.sync.notify_data_changed();
    Ok(())
}

#[tauri::command]
async fn alert_rules(state: State<'_, AppState>) -> IpcResult<Vec<AlertRule>> {
    Ok(state.services()?.stats.alert_rules().await?)
}

#[tauri::command]
async fn save_alert_rule(
    state: State<'_, AppState>,
    id: Option<i64>,
    draft: AlertRuleDraft,
) -> IpcResult<AlertRule> {
    Ok(state.services()?.stats.save_alert_rule(id, draft).await?)
}

#[tauri::command]
async fn delete_alert_rule(state: State<'_, AppState>, id: i64) -> IpcResult<()> {
    Ok(state.services()?.stats.delete_alert_rule(id).await?)
}

#[tauri::command]
async fn update_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> IpcResult<Settings> {
    let services = state.services()?;
    let previous = services.settings.get();
    // First, so that a refusal by the system does not leave a setting that lies.
    #[cfg(desktop)]
    if previous.launch_at_startup != settings.launch_at_startup {
        crate::desktop::set_launch_at_startup(&app, settings.launch_at_startup)
            .map_err(CoreError::System)?;
    }
    let saved = services.stats.update_settings(settings).await?;
    services.settings.set(saved.clone());

    if previous.sync_interval_minutes != saved.sync_interval_minutes {
        services.sync.reschedule();
    }
    #[cfg(desktop)]
    crate::desktop::apply_settings(&app, &previous, &saved);
    #[cfg(mobile)]
    drop(app);
    Ok(saved)
}

#[tauri::command]
async fn send_test_notification(app: AppHandle, state: State<'_, AppState>) -> IpcResult<()> {
    let settings = state.services()?.settings.get();
    notifications::show_test(&app, &settings).map_err(|error| CoreError::System(error).to_ipc())
}

#[tauri::command]
async fn sync_now(state: State<'_, AppState>) -> IpcResult<SyncReport> {
    Ok(state.services()?.sync.run().await?)
}
