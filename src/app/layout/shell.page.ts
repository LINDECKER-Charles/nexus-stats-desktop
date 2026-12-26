import { Component, computed, inject } from '@angular/core';
import { IonRouterOutlet, NavController } from '@ionic/angular';

import { ActiveProfile } from '../core/state/active-profile';
import { SessionStore } from '../core/state/session.store';
import { ErrorState } from '../shared/error-state/error-state';
import { Sidebar } from './sidebar/sidebar';
import { SyncBanner } from './sync-banner/sync-banner';
import { TabBar } from './tab-bar/tab-bar';
import { TopBar } from './top-bar/top-bar';

/** Frame around every page once an account is followed. */
@Component({
  selector: 'app-shell-page',
  imports: [ErrorState, IonRouterOutlet, Sidebar, SyncBanner, TabBar, TopBar],
  templateUrl: './shell.page.html',
  styleUrl: './shell.page.scss',
})
export class ShellPage {
  private readonly navigation = inject(NavController);
  private readonly active = inject(ActiveProfile);
  protected readonly session = inject(SessionStore);

  /** The profile on screen, as a list of one for the template to rebuild the pages with it. */
  protected readonly shownProfile = computed(() => {
    const memberId = this.active.memberId();
    return memberId === null ? [] : [memberId];
  });

  /** The guard lets the shell through while the session is unknown: sort it out here. */
  protected async retry(): Promise<void> {
    await this.session.load();
    if (this.session.status() !== 'error') {
      await this.navigation.navigateRoot(this.session.account() ? '/dashboard' : '/welcome');
    }
  }
}
