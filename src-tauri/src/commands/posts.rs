//! Posts under the mods, typed by the user.

use nexus_stats_core::domain::ModPostsReading;
use tauri::State;

use super::{IpcResult, announce, service};
use crate::state::AppState;

#[tauri::command]
pub async fn record_mod_posts(
    state: State<'_, AppState>,
    member_id: u32,
    readings: Vec<ModPostsReading>,
) -> IpcResult<()> {
    let service = service(&state, member_id).await?;
    service.record_mod_posts(readings).await?;
    announce(&state, member_id)
}
