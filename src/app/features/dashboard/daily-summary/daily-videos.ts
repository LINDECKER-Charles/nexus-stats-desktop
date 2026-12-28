import { Component, computed, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { FullNumberPipe, NearDatePipe } from '../../../core/format/format.pipes';
import type { DailySummary } from '../../../core/ipc/bindings/DailySummary';
import type { DailyVideo } from '../../../core/ipc/bindings/DailyVideo';
import type { Platform } from '../../../core/ipc/bindings/Platform';
import { Icon } from '../../../shared/icon/icon';
import { VideoThumbnail } from '../../../shared/video-thumbnail';
import { PLATFORMS } from '../../../shared/platform/platforms';
import { VideosBand } from './bands/videos-band';
import { BandNotePipe } from './bands/band-note.pipe';

interface Group {
  name: string | null;
  platforms: Map<Platform, DailyVideo[]>;
}

// Display every link. Only the independent platform bands own the totals.
export function groupVideos(videos: readonly DailyVideo[]) {
  const groups = new Map<string | null, Group>();
  for (const item of videos) {
    for (const mod of item.mods.length ? item.mods : [null]) {
      const uid = mod?.uid ?? null;
      const group = groups.get(uid) ?? {
        name: mod?.name ?? null,
        platforms: new Map<Platform, DailyVideo[]>(),
      };
      const platform = item.video.platform;
      const rows = group.platforms.get(platform) ?? [];
      rows.push(item);
      group.platforms.set(platform, rows);
      groups.set(uid, group);
    }
  }
  return [...groups].sort(([, a], [, b]) =>
    a.name === null ? 1 : b.name === null ? -1 : a.name.localeCompare(b.name),
  );
}

@Component({
  selector: 'app-daily-videos',
  imports: [
    TranslocoPipe,
    FullNumberPipe,
    NearDatePipe,
    Icon,
    VideoThumbnail,
    VideosBand,
    BandNotePipe,
  ],
  templateUrl: './daily-videos.html',
  styleUrl: './daily-videos.scss',
})
export class DailyVideos {
  readonly summary = input.required<DailySummary>();
  protected readonly brands = PLATFORMS;
  protected readonly counters = ['views', 'likes', 'comments'] as const;
  protected readonly groups = computed(() => groupVideos(this.summary().videos));
}
