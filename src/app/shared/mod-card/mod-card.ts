import { Component, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiDownload, mdiThumbUp, mdiUpdate, mdiUpload } from '@mdi/js';

import { CompactNumberPipe, FullNumberPipe, LongDatePipe } from '../../core/format/format.pipes';
import type { ModOverview } from '../../core/ipc/bindings/ModOverview';
import { Delta } from '../delta/delta';
import { Icon } from '../icon/icon';
import { ModThumbnail } from '../mod-thumbnail/mod-thumbnail';
import { RelativeTime } from '../relative-time/relative-time';

@Component({
  selector: 'app-mod-card',
  imports: [
    CompactNumberPipe,
    Delta,
    FullNumberPipe,
    Icon,
    LongDatePipe,
    ModThumbnail,
    RelativeTime,
    RouterLink,
    TranslocoPipe,
  ],
  templateUrl: './mod-card.html',
  styleUrl: './mod-card.scss',
})
export class ModCard {
  protected readonly icons = {
    downloads: mdiDownload,
    endorsements: mdiThumbUp,
    updated: mdiUpdate,
    published: mdiUpload,
  };

  readonly mod = input.required<ModOverview>();
}
