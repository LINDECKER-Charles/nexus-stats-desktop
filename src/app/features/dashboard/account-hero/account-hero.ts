import { Component, computed, inject, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiDownload, mdiEye, mdiHeart, mdiOpenInNew, mdiThumbUp, mdiTrayArrowDown } from '@mdi/js';

import type { Account } from '../../../core/ipc/bindings/Account';
import type { AccountTotals } from '../../../core/ipc/bindings/AccountTotals';
import type { DailySummary } from '../../../core/ipc/bindings/DailySummary';
import { PluralPipe } from '../../../core/i18n/plural.pipe';
import { SyncStore } from '../../../core/state/sync.store';
import { SyncAccount } from '../../../layout/sync-account';
import { Avatar } from '../../../shared/avatar/avatar';
import { Backdrop } from '../../../shared/backdrop/backdrop';
import { Button } from '../../../shared/button/button';
import { ExternalLink } from '../../../shared/external-link/external-link';
import { Icon } from '../../../shared/icon/icon';
import { NexusStatus } from '../../../shared/nexus-status/nexus-status';
import { StatTile } from '../../../shared/stat-tile/stat-tile';

/** Profile header: who is followed, and the totals with what today added to them. */
@Component({
  selector: 'app-account-hero',
  imports: [
    SyncAccount,
    Avatar,
    Backdrop,
    Button,
    ExternalLink,
    Icon,
    NexusStatus,
    PluralPipe,
    StatTile,
    TranslocoPipe,
  ],
  templateUrl: './account-hero.html',
  styleUrl: './account-hero.scss',
})
export class AccountHero {
  private readonly sync = inject(SyncStore);
  protected readonly icons = {
    downloads: mdiDownload,
    uniqueDownloads: mdiTrayArrowDown,
    endorsements: mdiThumbUp,
    kudos: mdiHeart,
    profileViews: mdiEye,
    external: mdiOpenInNew,
  };

  readonly account = input.required<Account>();
  readonly totals = input.required<AccountTotals>();
  readonly today = input.required<DailySummary>();

  /** Its mods were never read: only the account itself is known, and nothing is zero. */
  private readonly isJustAdded = computed(() => this.sync.lastSuccessAt() === null);
  protected readonly counts = computed(() =>
    this.isJustAdded() ? { downloads: null, endorsements: null, mods: null } : this.totals(),
  );
  /** Nothing to add to the total until downloads are read again today. */
  protected readonly downloadsToday = computed(() => {
    const { observed, totals } = this.today();
    return observed ? totals.downloads : undefined;
  });
  protected readonly endorsementsToday = computed(() =>
    this.isJustAdded() ? undefined : this.today().totals.endorsements,
  );
}
