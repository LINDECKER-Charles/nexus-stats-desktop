//! Figures typed by the user. Every change is announced, so that all the screens show it.

use nexus_stats_core::domain::{
    ModPostsReading, ModVideos, SocialAccount, SocialAccountDraft, SocialOverview, Video,
    VideoDraft, VideoPreview, VideoReading,
};
use tauri::State;

use super::{IpcResult, service};
use crate::state::AppState;

#[tauri::command]
pub async fn social_overview(
    state: State<'_, AppState>,
    member_id: u32,
) -> IpcResult<SocialOverview> {
    Ok(service(&state, member_id).await?.social_overview().await?)
}

#[tauri::command]
pub async fn save_social_account(
    state: State<'_, AppState>,
    member_id: u32,
    id: Option<i64>,
    draft: SocialAccountDraft,
) -> IpcResult<SocialAccount> {
    let service = service(&state, member_id).await?;
    let saved = service.save_social_account(id, draft).await?;
    announce(&state, member_id)?;
    Ok(saved)
}

#[tauri::command]
pub async fn delete_social_account(
    state: State<'_, AppState>,
    member_id: u32,
    id: i64,
) -> IpcResult<()> {
    let service = service(&state, member_id).await?;
    service.delete_social_account(id).await?;
    announce(&state, member_id)
}

#[tauri::command]
pub async fn record_followers(
    state: State<'_, AppState>,
    member_id: u32,
    account_id: i64,
    followers: u64,
) -> IpcResult<()> {
    let service = service(&state, member_id).await?;
    service.record_followers(account_id, followers).await?;
    announce(&state, member_id)
}

#[tauri::command]
pub async fn preview_video(
    state: State<'_, AppState>,
    member_id: u32,
    link: String,
) -> IpcResult<VideoPreview> {
    Ok(state
        .services()?
        .sync
        .preview_video(member_id, &link)
        .await?)
}

#[tauri::command]
pub async fn save_video(
    state: State<'_, AppState>,
    member_id: u32,
    id: Option<i64>,
    draft: VideoDraft,
) -> IpcResult<Video> {
    let service = service(&state, member_id).await?;
    let saved = service.save_video(id, draft).await?;
    announce(&state, member_id)?;
    Ok(saved)
}

#[tauri::command]
pub async fn delete_video(state: State<'_, AppState>, member_id: u32, id: i64) -> IpcResult<()> {
    service(&state, member_id).await?.delete_video(id).await?;
    announce(&state, member_id)
}

#[tauri::command]
pub async fn record_video_stats(
    state: State<'_, AppState>,
    member_id: u32,
    readings: Vec<VideoReading>,
) -> IpcResult<()> {
    let service = service(&state, member_id).await?;
    service.record_video_stats(readings).await?;
    announce(&state, member_id)
}

#[tauri::command]
pub async fn mod_videos(
    state: State<'_, AppState>,
    member_id: u32,
    mod_uid: String,
) -> IpcResult<ModVideos> {
    let service = service(&state, member_id).await?;
    Ok(service.mod_videos(&mod_uid).await?)
}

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

fn announce(state: &State<'_, AppState>, member_id: u32) -> IpcResult<()> {
    state.services()?.sync.notify_data_changed(member_id);
    Ok(())
}
