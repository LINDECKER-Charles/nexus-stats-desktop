import { Component, inject, input, signal } from '@angular/core';
import { NavController } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiOpenInNew } from '@mdi/js';

import { PluralPipe } from '../../core/i18n/plural.pipe';
import { Translator } from '../../core/i18n/translator';
import type { Account } from '../../core/ipc/bindings/Account';
import { SessionStore } from '../../core/state/session.store';
import { Avatar } from '../../shared/avatar/avatar';
import { Button } from '../../shared/button/button';
import { Dialogs } from '../../shared/dialog/dialogs';
import { ExternalLink } from '../../shared/external-link/external-link';
import { Icon } from '../../shared/icon/icon';
import { Panel } from '../../shared/panel/panel';
import { Toasts } from '../../shared/toast/toasts';
import { SettingRow } from './setting-row';

@Component({
  selector: 'app-account-panel',
  imports: [Avatar, Button, ExternalLink, Icon, Panel, PluralPipe, SettingRow, TranslocoPipe],
  template: `
    <app-panel [heading]="'settings.account.title' | transloco">
      <div class="account">
        <app-avatar [src]="account().avatarUrl" [size]="48" />
        <div class="account__text">
          <p class="account__name">{{ account().name }}</p>
          <p class="nsd-body-sm nsd-subdued">
            {{ account().publicModCount | plural: 'units.mods' }} ·
            {{ account().uniqueDownloads | plural: 'units.uniqueDownloads' }}
          </p>
        </div>
        <a appButton="secondary" size="sm" [appExternalLink]="account().profileUrl">
          <app-icon [path]="externalIcon" />
          {{ 'settings.account.viewProfile' | transloco }}
        </a>
      </div>
      <app-setting-row
        [label]="'settings.account.untrackRow' | transloco"
        [hint]="'settings.account.untrackHint' | transloco"
      >
        <button type="button" appButton="danger" size="sm" [busy]="leaving()" (click)="untrack()">
          {{ 'settings.account.untrack' | transloco }}
        </button>
      </app-setting-row>
    </app-panel>
  `,
  styles: `
    .account {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 12px;
      margin-bottom: 12px;
      padding-bottom: 16px;
      border-bottom: 1px solid var(--nsd-stroke-weak);
    }

    .account__text {
      flex: 1 1 200px;
      min-width: 0;
    }

    .account__name {
      color: var(--nsd-text-strong);
      font-size: 16px;
      font-weight: 600;
      line-height: 24px;
      overflow-wrap: anywhere;
    }
  `,
})
export class AccountPanel {
  private readonly session = inject(SessionStore);
  private readonly navigation = inject(NavController);
  private readonly dialogs = inject(Dialogs);
  private readonly toasts = inject(Toasts);
  private readonly translator = inject(Translator);
  protected readonly externalIcon = mdiOpenInNew;

  readonly account = input.required<Account>();
  protected readonly leaving = signal(false);

  protected async untrack(): Promise<void> {
    const confirmed = await this.dialogs.confirm({
      heading: this.translator.translate('settings.account.untrackTitle'),
      message: this.translator.translate('settings.account.untrackMessage', {
        name: this.account().name,
      }),
      confirmLabel: this.translator.translate('settings.account.untrack'),
      tone: 'danger',
    });
    if (!confirmed) {
      return;
    }
    this.leaving.set(true);
    try {
      await this.session.untrackAccount();
      // Not through `/`: the shell is already active, so its guard would not run again.
      // As a root: the pages of this account must not stay behind the welcome screen.
      await this.navigation.navigateRoot('/welcome');
    } catch (error) {
      this.toasts.showError(error);
    } finally {
      this.leaving.set(false);
    }
  }
}
