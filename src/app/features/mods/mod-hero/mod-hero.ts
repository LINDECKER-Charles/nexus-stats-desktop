import { Component, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import { IonRouterLinkWithHref } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiBellPlus, mdiChartLine, mdiEyeOff, mdiOpenInNew, mdiUpdate, mdiUpload } from '@mdi/js';

import { LongDatePipe } from '../../../core/format/format.pipes';
import type { ModOverview } from '../../../core/ipc/bindings/ModOverview';
import { Backdrop } from '../../../shared/backdrop/backdrop';
import { Button } from '../../../shared/button/button';
import { ExternalLink } from '../../../shared/external-link/external-link';
import { Icon } from '../../../shared/icon/icon';
import { ModThumbnail } from '../../../shared/mod-thumbnail/mod-thumbnail';

@Component({
  selector: 'app-mod-hero',
  imports: [
    Backdrop,
    Button,
    ExternalLink,
    Icon,
    IonRouterLinkWithHref,
    LongDatePipe,
    ModThumbnail,
    RouterLink,
    TranslocoPipe,
  ],
  templateUrl: './mod-hero.html',
  styleUrl: './mod-hero.scss',
})
export class ModHero {
  protected readonly icons = {
    adult: mdiEyeOff,
    alert: mdiBellPlus,
    analytics: mdiChartLine,
    external: mdiOpenInNew,
    published: mdiUpload,
    updated: mdiUpdate,
  };

  readonly mod = input.required<ModOverview>();
}
