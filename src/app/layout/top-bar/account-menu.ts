import {
  afterNextRender,
  afterRenderEffect,
  Component,
  DOCUMENT,
  ElementRef,
  inject,
  linkedSignal,
  viewChild,
} from '@angular/core';
import { RouterLink } from '@angular/router';
import { IonRouterLinkWithHref } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiAccountPlus, mdiCog, mdiOpenInNew } from '@mdi/js';

import type { Account } from '../../core/ipc/bindings/Account';
import { ProfileNavigation } from '../../core/routing/profile-navigation';
import { SessionStore } from '../../core/state/session.store';
import { Avatar } from '../../shared/avatar/avatar';
import { Dropdown } from '../../shared/dropdown/dropdown';
import { ExternalLink } from '../../shared/external-link/external-link';
import { Icon } from '../../shared/icon/icon';
import { Toasts } from '../../shared/toast/toasts';
import { SyncAccount } from '../sync-account';
import { ProfileOption } from './profile-option';

/** Whose statistics these are, and the way to those of the other profiles. */
@Component({
  selector: 'app-account-menu',
  imports: [
    SyncAccount,
    Avatar,
    Dropdown,
    ExternalLink,
    Icon,
    IonRouterLinkWithHref,
    ProfileOption,
    RouterLink,
    TranslocoPipe,
  ],
  templateUrl: './account-menu.html',
  styleUrl: './account-menu.scss',
})
export class AccountMenu {
  private readonly navigation = inject(ProfileNavigation);
  private readonly toasts = inject(Toasts);
  private readonly document = inject(DOCUMENT);
  private readonly trigger = viewChild<unknown, ElementRef<HTMLElement>>('trigger', {
    read: ElementRef,
  });
  protected readonly session = inject(SessionStore);
  protected readonly account = this.session.account;
  protected readonly icons = { add: mdiAccountPlus, external: mdiOpenInNew, settings: mdiCog };

  /**
   * Name of the profile that replaced another one, for screen readers: the page changes around the
   * menu, wherever the change was asked from.
   */
  protected readonly announced = linkedSignal<Account | null, string>({
    source: this.account,
    computation: (account, previous) =>
      !previous || previous.source?.memberId === account?.memberId
        ? (previous?.value ?? '')
        : (account?.name ?? ''),
  });

  constructor() {
    afterNextRender(() => {
      if (this.navigation.takeReturn()) {
        this.trigger()?.nativeElement.focus();
      }
    });
    let shown: number | undefined;
    afterRenderEffect(() => {
      const memberId = this.account()?.memberId;
      const isReplaced = shown !== undefined && memberId !== shown;
      shown = memberId;
      // The pages are built again with the profile: what had the focus may be gone with them.
      if (isReplaced && this.document.activeElement === this.document.body) {
        this.trigger()?.nativeElement.focus();
      }
    });
  }

  protected async show({ memberId }: Account): Promise<void> {
    try {
      await this.navigation.show(memberId);
    } catch (error) {
      this.toasts.showError(error);
    }
  }

  protected add(): void {
    void this.navigation.add();
  }
}
