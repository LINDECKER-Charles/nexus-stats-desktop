import { Component, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiChevronDown, mdiPlayBoxMultiple } from '@mdi/js';

import { PluralPipe } from '../../../core/i18n/plural.pipe';
import { Icon } from '../../../shared/icon/icon';
import { ModThumbnail } from '../../../shared/mod-thumbnail/mod-thumbnail';
import { PLATFORMS } from '../../../shared/platform/platforms';
import { VideoThumbnail } from '../../../shared/video-thumbnail';
import type { VideoGroup } from './video-breakdown';
import { VideoMetrics } from './video-metrics';

@Component({
  selector: 'app-video-mod-row',
  imports: [
    PluralPipe,
    Icon,
    ModThumbnail,
    RouterLink,
    TranslocoPipe,
    VideoMetrics,
    VideoThumbnail,
  ],
  templateUrl: './video-mod-row.html',
  styleUrl: './video-mod-row.scss',
})
export class VideoModRow {
  readonly group = input.required<VideoGroup>();
  readonly rank = input.required<number>();
  protected readonly brands = PLATFORMS;
  protected readonly icons = { expand: mdiChevronDown, fallback: mdiPlayBoxMultiple };
}
