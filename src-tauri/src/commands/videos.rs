//! Videos of the author: what was read on the platforms, and which ones are followed.

use nexus_stats_core::domain::{ModVideos, Video, VideoHistory, VideoLink, VideosOverview};
use tauri::State;

use super::{IpcResult, announce, service};
use crate::state::AppState;

#[tauri::command]
pub async fn videos(state: State<'_, AppState>, member_id: u32) -> IpcResult<VideosOverview> {
    Ok(service(&state, member_id).await?.videos().await?)
}

#[tauri::command]
pub async fn video_library(state: State<'_, AppState>, member_id: u32) -> IpcResult<Vec<Video>> {
    Ok(service(&state, member_id).await?.video_library().await?)
}

/// The figures of a video that was not followed come from a reading that goes on after the answer.
#[tauri::command]
pub async fn follow_videos(
    state: State<'_, AppState>,
    member_id: u32,
    links: Vec<VideoLink>,
) -> IpcResult<()> {
    let service = service(&state, member_id).await?;
    let has_new = service.follow_videos(links).await?;
    announce(&state, member_id)?;
    if has_new {
        state.services()?.videos.start(member_id);
    }
    Ok(())
}

#[tauri::command]
pub async fn unfollow_videos(
    state: State<'_, AppState>,
    member_id: u32,
    video_ids: Vec<i64>,
) -> IpcResult<()> {
    let service = service(&state, member_id).await?;
    service.unfollow_videos(video_ids).await?;
    announce(&state, member_id)
}

#[tauri::command]
pub async fn video_history(
    state: State<'_, AppState>,
    member_id: u32,
    video_id: i64,
) -> IpcResult<VideoHistory> {
    let service = service(&state, member_id).await?;
    Ok(service.video_history(video_id).await?)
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

/// Every channel that was read, or that failed, is announced on its own.
#[tauri::command]
pub async fn read_videos(state: State<'_, AppState>, member_id: u32) -> IpcResult<()> {
    Ok(state.services()?.videos.run(member_id).await?)
}
