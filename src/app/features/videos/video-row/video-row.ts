import { Component, computed, input, output } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiChartBar, mdiEyeOff, mdiPuzzleEdit } from '@mdi/js';

import type { Video } from '../../../core/ipc/bindings/Video';
import { Button } from '../../../shared/button/button';
import { Icon } from '../../../shared/icon/icon';
import { ReadFigure } from '../../../shared/read-figure/read-figure';
import { Tooltip } from '../../../shared/tooltip/tooltip';
import { missingFigure, VIDEO_COUNTERS } from '../video-counters';
import { VideoFacts } from './video-facts';
import { VideoMods } from './video-mods';
import { VideoThumbnail } from '../../../shared/video-thumbnail';

/** A followed video, what it is about and its latest figures. */
@Component({
  selector: 'app-video-row',
  imports: [
    Button,
    Icon,
    ReadFigure,
    RouterLink,
    Tooltip,
    TranslocoPipe,
    VideoFacts,
    VideoMods,
    VideoThumbnail,
  ],
  templateUrl: './video-row.html',
  styleUrl: './video-row.scss',
})
export class VideoRow {
  protected readonly icons = { analyse: mdiChartBar, edit: mdiPuzzleEdit, unfollow: mdiEyeOff };
  protected readonly counters = VIDEO_COUNTERS;

  readonly video = input.required<Video>();
  /** Uid of the mod whose page this is. */
  readonly onPageOf = input<string | null>(null);
  readonly edited = output();
  readonly unfollowed = output();

  protected readonly missing = computed(() => missingFigure(this.video().figures));
}
