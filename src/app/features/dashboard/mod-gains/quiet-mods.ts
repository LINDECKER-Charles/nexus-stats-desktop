import { Component, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiDownload, mdiThumbUp } from '@mdi/js';

import { FullNumberPipe } from '../../../core/format/format.pipes';
import type { ModDayStats } from '../../../core/ipc/bindings/ModDayStats';
import { Icon } from '../../../shared/icon/icon';
import { ModThumbnail } from '../../../shared/mod-thumbnail/mod-thumbnail';

/** Compact list of the mods whose counters did not move. */
@Component({
  selector: 'app-quiet-mods',
  imports: [FullNumberPipe, Icon, ModThumbnail, RouterLink, TranslocoPipe],
  template: `
    <ul>
      @for (stats of mods(); track stats.mod.uid) {
        <li class="row">
          <app-mod-thumbnail class="row__picture" [mod]="stats.mod" />
          <a class="row__name" [routerLink]="['/mods', stats.mod.uid]">{{ stats.mod.name }}</a>
          <span class="row__total">
            <app-icon [path]="icons.downloads" />
            <span class="nsd-sr-only">{{ 'metrics.downloads' | transloco }}</span>
            {{ stats.downloadsTotal | fullNumber }}
          </span>
          <span class="row__total">
            <app-icon [path]="icons.endorsements" />
            <span class="nsd-sr-only">{{ 'metrics.endorsements' | transloco }}</span>
            {{ stats.endorsementsTotal | fullNumber }}
          </span>
        </li>
      }
    </ul>
  `,
  styleUrl: './quiet-mods.scss',
})
export class QuietMods {
  protected readonly icons = { downloads: mdiDownload, endorsements: mdiThumbUp };

  readonly mods = input.required<readonly ModDayStats[]>();
}
