import { inject, Injectable } from '@angular/core';

import type { ModPostsReading } from '../ipc/bindings/ModPostsReading';
import type { SocialAccount } from '../ipc/bindings/SocialAccount';
import type { SocialAccountDraft } from '../ipc/bindings/SocialAccountDraft';
import type { Video } from '../ipc/bindings/Video';
import type { VideoDraft } from '../ipc/bindings/VideoDraft';
import type { VideoPreview } from '../ipc/bindings/VideoPreview';
import type { VideoReading } from '../ipc/bindings/VideoReading';
import { rejectingWithIpcError } from '../ipc/ipc-error';
import { NexusStatsApi } from '../ipc/nexus-stats-api';

/**
 * What the user types about videos, social accounts and posts. The caller names the profile that it
 * showed. The stores reload by themselves: every change is told by `dataChanged$`.
 */
@Injectable({ providedIn: 'root' })
export class SocialCommands {
  private readonly api = inject(NexusStatsApi);

  previewVideo(memberId: number, link: string): Promise<VideoPreview> {
    return rejectingWithIpcError(() => this.api.previewVideo(memberId, link));
  }

  /** @param id `null` to add a video. */
  saveVideo(memberId: number, id: number | null, draft: VideoDraft): Promise<Video> {
    return rejectingWithIpcError(() => this.api.saveVideo(memberId, id, draft));
  }

  deleteVideo(memberId: number, id: number): Promise<void> {
    return rejectingWithIpcError(() => this.api.deleteVideo(memberId, id));
  }

  recordVideoStats(memberId: number, readings: VideoReading[]): Promise<void> {
    return rejectingWithIpcError(() => this.api.recordVideoStats(memberId, readings));
  }

  recordModPosts(memberId: number, readings: ModPostsReading[]): Promise<void> {
    return rejectingWithIpcError(() => this.api.recordModPosts(memberId, readings));
  }

  /** @param id `null` to add an account. */
  saveAccount(
    memberId: number,
    id: number | null,
    draft: SocialAccountDraft,
  ): Promise<SocialAccount> {
    return rejectingWithIpcError(() => this.api.saveSocialAccount(memberId, id, draft));
  }

  deleteAccount(memberId: number, id: number): Promise<void> {
    return rejectingWithIpcError(() => this.api.deleteSocialAccount(memberId, id));
  }

  recordFollowers(memberId: number, accountId: number, followers: number): Promise<void> {
    return rejectingWithIpcError(() => this.api.recordFollowers(memberId, accountId, followers));
  }
}
