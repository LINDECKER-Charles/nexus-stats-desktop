import { inject, Injectable } from '@angular/core';
import { Router } from '@angular/router';
import { NavController } from '@ionic/angular';

import { SessionStore } from '../state/session.store';

const ADD_PROFILE = '/add-profile';
const MODS = '/mods';

/** Moves between profiles without leaving an address that only made sense for one of them. */
@Injectable({ providedIn: 'root' })
export class ProfileNavigation {
  private readonly router = inject(Router);
  private readonly navigation = inject(NavController);
  private readonly session = inject(SessionStore);
  private origin = '/';

  /** Shows a profile on the page already open. */
  async show(memberId: number): Promise<void> {
    if (this.router.url.startsWith(`${MODS}/`)) {
      // The other profile does not have this mod.
      await this.navigation.navigateRoot(MODS);
    }
    await this.session.activateProfile(memberId);
  }

  /** As a root: the pages are built again on the way back, for whichever profile is then shown. */
  async add(): Promise<void> {
    this.origin = this.router.url;
    await this.navigation.navigateRoot(ADD_PROFILE);
  }

  async cancelAdding(): Promise<void> {
    await this.navigation.navigateRoot(this.origin);
  }
}
