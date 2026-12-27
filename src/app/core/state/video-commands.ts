import { computed, inject, Injectable, signal } from '@angular/core';

import type { VideoLink } from '../ipc/bindings/VideoLink';
import { rejectingWithIpcError } from '../ipc/ipc-error';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { ActiveProfile } from './active-profile';

/**
 * What the user decides about the videos. The caller names the profile that it showed: every one
 * numbers its videos on its own. The stores reload by themselves, told by `dataChanged$`.
 */
@Injectable({ providedIn: 'root' })
export class VideoCommands {
  private readonly api = inject(NexusStatsApi);
  private readonly profile = inject(ActiveProfile);
  private readonly readings = signal<readonly number[]>([]);

  /** The platforms are being asked for the figures of the profile on screen. */
  readonly reading = computed(() => {
    const memberId = this.profile.memberId();
    return memberId !== null && this.readings().includes(memberId);
  });

  /** Follows them and replaces their mods, or changes nothing at all. */
  follow(memberId: number, links: VideoLink[]): Promise<void> {
    return rejectingWithIpcError(() => this.api.followVideos(memberId, links));
  }

  unfollow(memberId: number, videoIds: number[]): Promise<void> {
    return rejectingWithIpcError(() => this.api.unfollowVideos(memberId, videoIds));
  }

  /** Kept here rather than by the page: it goes on when the page is left. */
  async read(memberId: number): Promise<void> {
    this.readings.update((members) => [...members, memberId]);
    try {
      await rejectingWithIpcError(() => this.api.readVideos(memberId));
    } finally {
      this.readings.update((members) => members.filter((member) => member !== memberId));
    }
  }
}
