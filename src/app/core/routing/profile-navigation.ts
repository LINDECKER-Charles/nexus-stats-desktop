import { inject, Injectable } from '@angular/core';
import { Router } from '@angular/router';
import { NavController } from '@ionic/angular';

import { SessionStore } from '../state/session.store';
import { sharedUrl } from './detail-url';
import { UnsavedInput } from './unsaved-input';

const ADD_PROFILE = '/add-profile';
const HOME = '/';

/** Moves between profiles without leaving an address that only made sense for one of them. */
@Injectable({ providedIn: 'root' })
export class ProfileNavigation {
  private readonly router = inject(Router);
  private readonly navigation = inject(NavController);
  private readonly session = inject(SessionStore);
  private readonly unsaved = inject(UnsavedInput);
  private origin = HOME;
  private returning = false;

  /**
   * Shows a profile on the page already open.
   *
   * @returns `false` when the user would rather keep what they were typing.
   */
  async show(memberId: number): Promise<boolean> {
    if (memberId !== this.session.account()?.memberId) {
      const allowed = this.unsaved.mayLose();
      if (allowed !== true && !(await allowed)) {
        return false;
      }
      const url = sharedUrl(this.router.url);
      if (url !== this.router.url) {
        // Nothing to go back to either.
        await this.navigation.navigateRoot(url, { replaceUrl: true });
      }
    }
    await this.session.activateProfile(memberId);
    return true;
  }

  /** As a root: the pages are built again on the way back, for whichever profile is then shown. */
  async add(): Promise<void> {
    if (this.router.url !== ADD_PROFILE) {
      this.origin = this.router.url;
    }
    await this.navigation.navigateRoot(ADD_PROFILE);
  }

  /** Back to the page left by `add`. */
  async cancelAdding(): Promise<void> {
    await this.leave(this.origin);
  }

  /** To the dashboard of the profile just added. */
  async finishAdding(): Promise<void> {
    await this.leave(HOME);
  }

  /** Whether the form that adds a profile was just left. Asked once by the menu it opens from. */
  takeReturn(): boolean {
    const { returning } = this;
    this.returning = false;
    return returning;
  }

  private async leave(url: string): Promise<void> {
    this.returning = true;
    await this.navigation.navigateRoot(url);
  }
}
