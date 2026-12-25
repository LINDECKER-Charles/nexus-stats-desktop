import { Component, computed, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiDownload, mdiOpenInNew, mdiPuzzle, mdiThumbUp, mdiTrayArrowDown } from '@mdi/js';

import type { Account } from '../../../core/ipc/bindings/Account';
import type { AccountTotals } from '../../../core/ipc/bindings/AccountTotals';
import type { DailySummary } from '../../../core/ipc/bindings/DailySummary';
import { PluralPipe } from '../../../core/i18n/plural.pipe';
import { Avatar } from '../../../shared/avatar/avatar';
import { Backdrop } from '../../../shared/backdrop/backdrop';
import { Button } from '../../../shared/button/button';
import { ExternalLink } from '../../../shared/external-link/external-link';
import { Icon } from '../../../shared/icon/icon';
import { StatTile } from '../../../shared/stat-tile/stat-tile';

/** Profile header: who is followed, and the totals with what today added to them. */
@Component({
  selector: 'app-account-hero',
  imports: [Avatar, Backdrop, Button, ExternalLink, Icon, PluralPipe, StatTile, TranslocoPipe],
  templateUrl: './account-hero.html',
  styleUrl: './account-hero.scss',
})
export class AccountHero {
  protected readonly icons = {
    downloads: mdiDownload,
    uniqueDownloads: mdiTrayArrowDown,
    endorsements: mdiThumbUp,
    mods: mdiPuzzle,
    external: mdiOpenInNew,
  };

  readonly account = input.required<Account>();
  readonly totals = input.required<AccountTotals>();
  readonly today = input.required<DailySummary>();

  /** Nothing to add to the total until downloads are read again today. */
  protected readonly downloadsToday = computed(() => {
    const { observed, totals } = this.today();
    return observed ? totals.downloads : undefined;
  });
}
