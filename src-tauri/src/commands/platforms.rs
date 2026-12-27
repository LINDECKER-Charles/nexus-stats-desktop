//! Accesses of the author to the platforms where the videos are.

use nexus_stats_core::domain::{AccessGrant, Channel, Platform, PlatformAccess};
use tauri::State;

use super::{IpcResult, service};
use crate::state::AppState;

#[tauri::command]
pub async fn platform_access(state: State<'_, AppState>) -> IpcResult<Vec<PlatformAccess>> {
    Ok(state.services()?.accesses.platform_access().await?)
}

/// Lasts until the user answered in the browser, then until the videos were listed.
#[tauri::command]
pub async fn connect_platform(
    state: State<'_, AppState>,
    member_id: u32,
    platform: Platform,
    grant: AccessGrant,
) -> IpcResult<Channel> {
    // Before anything is asked to the user.
    service(&state, member_id).await?;
    let services = state.services()?;
    let granted = services.accesses.grant(member_id, platform, grant).await;
    // The UI only tells what to do. No error of a platform repeats an access.
    let remote =
        granted.inspect_err(|error| log::warn!("a platform was not connected: {error}"))?;
    Ok(services
        .videos
        .connect(member_id, platform, &remote)
        .await?)
}

#[tauri::command]
pub async fn cancel_connection(state: State<'_, AppState>) -> IpcResult<()> {
    state.services()?.accesses.cancel();
    Ok(())
}

#[tauri::command]
pub async fn disconnect_platform(
    state: State<'_, AppState>,
    member_id: u32,
    platform: Platform,
) -> IpcResult<()> {
    let services = state.services()?;
    Ok(services.videos.disconnect(member_id, platform).await?)
}
