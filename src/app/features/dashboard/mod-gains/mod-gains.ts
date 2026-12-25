import { Component, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiDownload, mdiThumbUp } from '@mdi/js';

import { FullNumberPipe } from '../../../core/format/format.pipes';
import type { ModDayStats } from '../../../core/ipc/bindings/ModDayStats';
import { Delta } from '../../../shared/delta/delta';
import { Icon } from '../../../shared/icon/icon';
import { ModThumbnail } from '../../../shared/mod-thumbnail/mod-thumbnail';

/** Row of the ranking: position, mod, gains of the day above the totals they led to. */
@Component({
  selector: 'app-mod-gains',
  imports: [Delta, FullNumberPipe, Icon, ModThumbnail, RouterLink, TranslocoPipe],
  templateUrl: './mod-gains.html',
  styleUrl: './mod-gains.scss',
})
export class ModGains {
  protected readonly icons = { downloads: mdiDownload, endorsements: mdiThumbUp };

  readonly stats = input.required<ModDayStats>();
  /** Whether downloads were read that day: they are unknown otherwise. */
  readonly observed = input.required<boolean>();
  readonly rank = input.required<number>();
}
