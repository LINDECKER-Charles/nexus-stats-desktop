import { afterNextRender, Component, inject, Injector, signal, viewChild } from '@angular/core';
import { IonContent, NavController, type ViewDidEnter, type ViewWillEnter } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiShieldCheck } from '@mdi/js';

import type { Account } from '../../core/ipc/bindings/Account';
import type { ErrorCode } from '../../core/ipc/bindings/ErrorCode';
import { toIpcError } from '../../core/ipc/ipc-error';
import { SessionStore } from '../../core/state/session.store';
import { Backdrop } from '../../shared/backdrop/backdrop';
import { Icon } from '../../shared/icon/icon';
import { AccountPreview } from './account-preview';
import { AccountSearch } from './account-search';

/** First screen: choose the account to follow. */
@Component({
  selector: 'app-onboarding-page',
  imports: [AccountPreview, AccountSearch, Backdrop, Icon, IonContent, TranslocoPipe],
  templateUrl: './onboarding.page.html',
  styleUrl: './onboarding.page.scss',
})
export class OnboardingPage implements ViewWillEnter, ViewDidEnter {
  private readonly session = inject(SessionStore);
  private readonly navigation = inject(NavController);
  private readonly injector = inject(Injector);
  private readonly searchForm = viewChild(AccountSearch);
  private readonly previewCard = viewChild(AccountPreview);
  protected readonly privacyIcon = mdiShieldCheck;

  protected readonly account = signal<Account | null>(null);
  protected readonly tracking = signal(false);
  protected readonly failureCode = signal<ErrorCode | null>(null);

  ionViewWillEnter(): void {
    this.account.set(null);
    this.failureCode.set(null);
  }

  ionViewDidEnter(): void {
    this.searchForm()?.focus();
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

  protected async follow(account: Account): Promise<void> {
    this.failureCode.set(null);
    this.tracking.set(true);
    try {
      await this.session.trackAccount(account.memberId);
      // As a root: nothing kept from a previously followed account may come back.
      await this.navigation.navigateRoot('/');
    } catch (error) {
      this.failureCode.set(toIpcError(error).code);
    } finally {
      this.tracking.set(false);
    }
  }

  private afterRender(run: () => void): void {
    afterNextRender({ read: run }, { injector: this.injector });
  }
}
