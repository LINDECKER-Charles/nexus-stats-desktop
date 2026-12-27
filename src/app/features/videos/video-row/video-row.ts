import { Component, computed, input, output } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiDelete, mdiPencil } from '@mdi/js';

import { LongDatePipe } from '../../../core/format/format.pipes';
import type { Video } from '../../../core/ipc/bindings/Video';
import { Button } from '../../../shared/button/button';
import { ExternalLink } from '../../../shared/external-link/external-link';
import { Icon } from '../../../shared/icon/icon';
import { PLATFORMS } from '../../../shared/platform/platforms';
import { Tooltip } from '../../../shared/tooltip/tooltip';
import { TypedFigure } from '../../../shared/typed-figure/typed-figure';
import { VIDEO_COUNTERS } from '../counters';
import { VideoThumbnail } from './video-thumbnail';

/** A video, what it is about and its latest figures. */
@Component({
  selector: 'app-video-row',
  imports: [
    Button,
    ExternalLink,
    Icon,
    LongDatePipe,
    RouterLink,
    Tooltip,
    TranslocoPipe,
    TypedFigure,
    VideoThumbnail,
  ],
  templateUrl: './video-row.html',
  styleUrl: './video-row.scss',
})
export class VideoRow {
  protected readonly icons = { edit: mdiPencil, remove: mdiDelete };
  protected readonly counters = VIDEO_COUNTERS;

  readonly video = input.required<Video>();
  /** Uids of the mods that have a page here; `null` as long as they are not known. */
  readonly publicMods = input<ReadonlySet<string> | null>(null);
  /** On the page of a mod, only the others are named, and the video is not deleted by mistake. */
  readonly onPageOf = input<string | null>(null);
  readonly edited = output();
  readonly removed = output();

  protected readonly platform = computed(() => PLATFORMS[this.video().platform]);
  protected readonly mods = computed(() =>
    this.video().mods.filter((mod) => mod.uid !== this.onPageOf()),
  );
}
