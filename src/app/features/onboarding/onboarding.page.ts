import {
  afterNextRender,
  Component,
  computed,
  inject,
  Injector,
  signal,
  viewChild,
} from '@angular/core';
import {
  IonContent,
  type ViewDidEnter,
  type ViewWillEnter,
  type ViewWillLeave,
} from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiArrowLeft, mdiShieldCheck } from '@mdi/js';

import type { Account } from '../../core/ipc/bindings/Account';
import type { ErrorCode } from '../../core/ipc/bindings/ErrorCode';
import { toIpcError } from '../../core/ipc/ipc-error';
import { ProfileNavigation } from '../../core/routing/profile-navigation';
import { SessionStore } from '../../core/state/session.store';
import { Backdrop } from '../../shared/backdrop/backdrop';
import { Button } from '../../shared/button/button';
import { Icon } from '../../shared/icon/icon';
import { Toasts } from '../../shared/toast/toasts';
import { AccountPreview } from './account-preview';
import { AccountSearch } from './account-search';

/** Chooses an account to follow: the first screen, then the way to add a profile. */
import { UpdateControl } from '../../layout/update-control';
import { CloudControl } from '../../layout/cloud-control';

@Component({
  selector: 'app-onboarding-page',
  imports: [
    UpdateControl,
    CloudControl,
    AccountPreview,
    AccountSearch,
    Backdrop,
    Button,
    Icon,
    IonContent,
    TranslocoPipe,
  ],
  templateUrl: './onboarding.page.html',
  styleUrl: './onboarding.page.scss',
})
export class OnboardingPage implements ViewWillEnter, ViewDidEnter, ViewWillLeave {
  private readonly session = inject(SessionStore);
  private readonly profiles = inject(ProfileNavigation);
  private readonly toasts = inject(Toasts);
  private readonly injector = inject(Injector);
  private readonly searchForm = viewChild(AccountSearch);
  private readonly previewCard = viewChild(AccountPreview);
  protected readonly icons = { back: mdiArrowLeft, privacy: mdiShieldCheck };

  protected readonly title = computed(() =>
    this.session.isDesktop() ? 'app.name' : 'app.mobileName',
  );
  /** Decided on arrival: the new account is on the list before this screen is left. */
  protected readonly adding = this.session.account() !== null;

  protected readonly account = signal<Account | null>(null);
  /** Found, but already on the list: there is nothing to follow, only to show. */
  protected readonly alreadyFollowed = computed(
    () =>
      !this.tracking() &&
      this.session.profiles().some(({ account }) => account.memberId === this.account()?.memberId),
  );
  protected readonly tracking = signal(false);
  protected readonly failureCode = signal<ErrorCode | null>(null);
  private left = false;

  ionViewWillEnter(): void {
    this.left = false;
    this.account.set(null);
    this.failureCode.set(null);
  }

  ionViewDidEnter(): void {
    this.searchForm()?.focus();
  }

  ionViewWillLeave(): void {
    this.left = true;
  }

  protected preview(account: Account): void {
    this.account.set(account);
    this.afterRender(() => this.previewCard()?.focus());
  }

  protected startOver(): void {
    this.account.set(null);
    this.failureCode.set(null);
    this.afterRender(() => this.searchForm()?.focus());
  }

  protected leave(): void {
    this.left = true;
    // The account may be shown by the time the page left before is open again.
    void (this.tracking() ? this.profiles.finishAdding() : this.profiles.cancelAdding());
  }

  protected async follow(account: Account): Promise<void> {
    this.failureCode.set(null);
    this.tracking.set(true);
    try {
      await this.session.addProfile(account.memberId);
      if (!this.left) {
        await this.profiles.finishAdding();
      }
    } catch (error) {
      if (this.left) {
        this.toasts.showError(error);
      } else {
        this.failureCode.set(toIpcError(error).code);
      }
    } finally {
      this.tracking.set(false);
    }
  }

  private afterRender(run: () => void): void {
    afterNextRender({ read: run }, { injector: this.injector });
  }
}
