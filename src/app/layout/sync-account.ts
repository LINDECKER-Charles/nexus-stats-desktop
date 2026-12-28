import { Component, inject, Injector, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiAccountCircleOutline, mdiChevronRight, mdiShieldCheckOutline } from '@mdi/js';

import { Translator } from '../core/i18n/translator';
import { Dialogs } from '../shared/dialog/dialogs';
import { Icon } from '../shared/icon/icon';
import { CloudDialog, CloudStore } from './cloud-control';

@Component({
  selector: 'app-sync-account',
  imports: [Icon, TranslocoPipe],
  template: `
    @let state = cloud.state();
    @let info = cloud.data();
    <button
      type="button"
      (click)="open()"
      [class.compact]="compact()"
      [attr.title]="'cloud.title' | transloco"
    >
      <app-icon [path]="person" [size]="21" />
      <span class="content">
        <span class="status">
          <strong>{{ 'cloud.accountStatus' | transloco }}</strong>
          <span
            class="value"
            [class.online]="state === 'connected'"
            [class.warning]="['partial', 'offline', 'unavailable', 'revoked'].includes(state)"
          >
            <i aria-hidden="true"></i>{{ 'cloud.' + state | transloco }}
          </span>
        </span>
        @if (!compact() && info?.account; as account) {
          <span class="details">
            <span>{{ (account.admin ? 'cloud.admin' : 'cloud.member') | transloco }}</span>
            <span>{{ 'cloud.devices' | transloco: { count: account.devices } }}</span>
            @if (account.totp) {
              <span class="factor"
                ><app-icon [path]="shield" [size]="16" />{{ 'cloud.secured' | transloco }}</span
              >
            }
          </span>
        }
      </span>
      <app-icon [path]="next" [size]="20" />
    </button>
  `,
  styles: `
    :host {
      display: block;
      min-width: 0;
    }
    button {
      width: 100%;
      display: flex;
      align-items: center;
      gap: 12px;
      text-align: left;
      color: var(--nsd-text-moderate);
      background: var(--nsd-surface-translucent-low);
      padding: 12px 16px;
      border-radius: var(--nsd-radius-sm);
      font-size: 14px;
      line-height: 20px;
      cursor: pointer;
    }
    button:hover,
    button:focus-visible {
      background: var(--nsd-surface-mid);
    }
    .content,
    .status,
    .details,
    .value,
    .factor {
      display: flex;
      align-items: center;
      flex-wrap: wrap;
      gap: 5px 16px;
    }
    .content {
      flex: 1;
      justify-content: space-between;
    }
    strong {
      color: var(--nsd-text-strong);
      font-weight: 600;
    }
    .value,
    .factor {
      gap: 6px;
    }
    .value i {
      width: 7px;
      height: 7px;
      border-radius: 50%;
      background: currentColor;
    }
    .online,
    .factor app-icon {
      color: var(--nsd-success-strong);
    }
    .warning {
      color: var(--nsd-danger-strong);
    }
    .details {
      color: var(--nsd-text-translucent-moderate);
      font-size: 13px;
    }
    .compact {
      padding: 9px 12px;
      font-size: 13px;
      gap: 8px;
    }
    .compact .status {
      gap: 2px 8px;
    }
    @media (max-width: 560px) {
      button {
        padding: 10px;
        gap: 8px;
      }
      .content,
      .status,
      .details {
        gap: 4px 10px;
      }
      .details {
        font-size: 12px;
      }
    }
  `,
})
export class SyncAccount {
  readonly compact = input(false);
  protected readonly cloud = inject(CloudStore);
  private readonly injector = inject(Injector);
  private readonly translator = inject(Translator);
  protected readonly person = mdiAccountCircleOutline;
  protected readonly next = mdiChevronRight;
  protected readonly shield = mdiShieldCheckOutline;
  protected open(): void {
    this.cloud.failed.set(false);
    void this.cloud.refresh();
    void this.injector
      .get(Dialogs)
      .open(CloudDialog, { label: this.translator.translate('cloud.title') });
  }
}
