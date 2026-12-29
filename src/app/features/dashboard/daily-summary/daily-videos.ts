import { Component, computed, input, linkedSignal, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiChevronDown, mdiInformationOutline } from '@mdi/js';

import { NearDatePipe } from '../../../core/format/format.pipes';
import { addDays } from '../../../core/format/local-day';
import type { DailySummary } from '../../../core/ipc/bindings/DailySummary';
import type { Platform } from '../../../core/ipc/bindings/Platform';
import { Icon } from '../../../shared/icon/icon';
import { PLATFORMS } from '../../../shared/platform/platforms';
import { Tabs } from '../../../shared/tabs/tabs';
import { VideosBand } from './bands/videos-band';
import { videoBreakdown } from './video-breakdown';
import { VideoMetrics } from './video-metrics';
import { VideoModRow } from './video-mod-row';

@Component({
  selector: 'app-daily-videos',
  imports: [TranslocoPipe, NearDatePipe, Icon, Tabs, VideosBand, VideoMetrics, VideoModRow],
  templateUrl: './daily-videos.html',
  styleUrl: './daily-videos.scss',
})
export class DailyVideos {
  readonly summary = input.required<DailySummary>();
  protected readonly brands = PLATFORMS;
  protected readonly icons = { expand: mdiChevronDown, info: mdiInformationOutline };
  protected readonly days = signal(1);
  protected readonly start = computed(() => addDays(this.summary().day, 1 - this.days()));
  protected readonly filter = linkedSignal<DailySummary, Platform | null>({
    source: this.summary,
    computation: (summary, previous) =>
      summary.videos.some(
        (row) => row.video.platform === previous?.value && row.publishedOn <= summary.day,
      )
        ? (previous?.value ?? null)
        : null,
  });
  protected readonly data = computed(() =>
    videoBreakdown(this.summary().videos, this.summary().day, this.days(), this.filter()),
  );
  protected readonly hasPartial = computed(() =>
    this.data().platforms.some(({ metrics }) =>
      Object.values(metrics).some(
        (m) => (m.gain !== null && m.partial) || (m.total !== null && m.totalPartial),
      ),
    ),
  );
  protected readonly secondary = computed(() => [
    {
      label: 'summary.videoUnknown',
      groups: this.data().unknown,
      offset: this.data().active.length,
    },
    {
      label: 'summary.videoQuiet',
      groups: this.data().quiet,
      offset: this.data().active.length + this.data().unknown.length,
    },
  ]);

  protected toggle(platform: Platform): void {
    this.filter.update((value) => (value === platform ? null : platform));
  }
}
