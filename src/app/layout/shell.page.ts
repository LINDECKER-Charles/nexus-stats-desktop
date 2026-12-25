import { Component, inject } from '@angular/core';
import { IonRouterOutlet, NavController } from '@ionic/angular';

import { SessionStore } from '../core/state/session.store';
import { UnreadStore } from '../core/state/unread.store';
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
  private readonly unread = inject(UnreadStore);
  protected readonly session = inject(SessionStore);

  constructor() {
    void this.unread.load();
  }

  /** The guard lets the shell through while the session is unknown: sort it out here. */
  protected async retry(): Promise<void> {
    await this.session.load();
    if (this.session.status() !== 'error') {
      void this.unread.load();
      await this.navigation.navigateRoot(this.session.account() ? '/dashboard' : '/welcome');
    }
  }
}
