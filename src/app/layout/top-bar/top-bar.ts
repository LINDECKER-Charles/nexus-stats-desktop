import { Component, computed, inject } from '@angular/core';
import { toSignal } from '@angular/core/rxjs-interop';
import { NavigationEnd, Router, RouterLink } from '@angular/router';
import { IonRouterLinkWithHref } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiChevronRight } from '@mdi/js';
import { filter, map } from 'rxjs';

import { ModDetailStore } from '../../core/state/mod-detail.store';
import { SessionStore } from '../../core/state/session.store';
import { Icon } from '../../shared/icon/icon';
import { modUidIn, navigationItemFor } from '../navigation';
import { AccountMenu } from './account-menu';
import { SyncControl } from './sync-control';

/** Where the user is, how fresh the data is, and whose statistics these are. */
@Component({
  selector: 'app-top-bar',
  imports: [AccountMenu, Icon, IonRouterLinkWithHref, RouterLink, SyncControl, TranslocoPipe],
  templateUrl: './top-bar.html',
  styleUrl: './top-bar.scss',
  host: { role: 'banner' },
})
export class TopBar {
  private readonly router = inject(Router);
  private readonly mod = inject(ModDetailStore);
  private readonly session = inject(SessionStore);
  protected readonly separator = mdiChevronRight;

  private readonly url = toSignal(
    this.router.events.pipe(
      filter((event) => event instanceof NavigationEnd),
      map((event) => event.urlAfterRedirects),
    ),
    { initialValue: this.router.url },
  );
  protected readonly section = computed(() => navigationItemFor(this.url()));
  /** Shown on a narrow window, where the account button has no room for a name. */
  protected readonly owner = computed(() =>
    this.session.profiles().length > 1 ? this.session.account()?.name : null,
  );
  /** Set on the page of a mod; the name comes once the mod is loaded. */
  protected readonly modCrumb = computed(() => {
    const uid = modUidIn(this.url());
    if (uid === null) {
      return null;
    }
    const overview = this.mod.data()?.overview;
    return { name: overview?.uid === uid ? overview.name : null };
  });
}
