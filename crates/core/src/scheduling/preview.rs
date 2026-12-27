use std::time::Duration;

use super::SyncCoordinator;
use crate::domain::VideoPreview;
use crate::error::CoreResult;

/// The user is looking at the form: past that, typing the title is faster.
const PATIENCE: Duration = Duration::from_secs(5);

impl SyncCoordinator {
    /// Tells what a link leads to. The title is only a help: without an answer, the user types it.
    /// A limit met here counts for every synchronisation, and nothing is asked while one lasts.
    pub async fn preview_video(&self, member_id: u32, link: &str) -> CoreResult<VideoPreview> {
        let service = self.profiles.service(member_id).await?;
        let preview = service.recognise_video(link).await?;
        if !self.agenda().accepts_requests(self.clock.now()) {
            return Ok(preview);
        }
        let answer = tokio::time::timeout(PATIENCE, service.complete_preview(preview.clone()));
        match answer.await.map(|answer| self.heed(answer)) {
            Ok(Ok(complete)) => return Ok(complete),
            Ok(Err(error)) => log::info!("the title of a video was not found: {error}"),
            Err(_) => log::info!("the title of a video took too long to come"),
        }
        Ok(preview)
    }
}
