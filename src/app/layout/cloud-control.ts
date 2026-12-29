import {
  Component,
  Injector,
  ElementRef,
  viewChild,
  inject,
  Injectable,
  signal,
} from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';

import { Router } from '@angular/router';
import { SessionStore } from '../core/state/session.store';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiCloudOutline, mdiCloudCheckOutline, mdiCloudOffOutline, mdiOpenInNew } from '@mdi/js';
import { timer } from 'rxjs';
import { LanguageService } from '../core/i18n/language.service';
import { Translator } from '../core/i18n/translator';
import { NexusStatsApi } from '../core/ipc/nexus-stats-api';
import { Resource } from '../core/state/resource';

import { Button } from '../shared/button/button';
import { Dialogs } from '../shared/dialog/dialogs';
import { DialogRef } from '../shared/dialog/dialog-ref';
import { ModalFrame } from '../shared/dialog/modal-frame';
import { Icon } from '../shared/icon/icon';

@Injectable({ providedIn: 'root' })
export class CloudStore {
  private readonly api = inject(NexusStatsApi);
  private readonly injector = inject(Injector);
  private readonly session = inject(SessionStore);
  private readonly status = new Resource(() => this.api.cloudStatus());
  readonly data = this.status.data;
  readonly error = this.status.error;
  readonly busy = signal(false);
  readonly failed = signal(false);
  constructor() {
    void this.refresh();
    timer(15000, 15000)
      .pipe(takeUntilDestroyed())
      .subscribe(() => void this.refresh());
    this.api.cloudChanged$.pipe(takeUntilDestroyed()).subscribe(() => {
      void this.refresh();
      void this.session.whenCloudApplied().then(() => {
        const router = this.injector.get(Router);
        if (router.url === '/welcome' && this.session.account())
          void router.navigateByUrl('/dashboard', { replaceUrl: true });
      });
    });
  }
  state(): string {
    const status = this.data();
    if (this.error()) return 'unavailable';
    if (!status) return 'connecting';
    if (['standalone', 'offline', 'revoked', 'connecting'].includes(status.role))
      return status.role;
    if ([status.videos, status.tracking, status.social].includes('error')) return 'partial';
    if ([status.videos, status.tracking].includes('syncing')) return 'syncing';
    return 'connected';
  }
  refresh(): Promise<void> {
    return this.status.status() === 'idle' ? this.status.load(null) : this.status.refresh();
  }
  async run(action: () => Promise<void>): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    this.failed.set(false);
    try {
      await action();
      await this.refresh();
    } catch {
      this.failed.set(true);
    } finally {
      this.busy.set(false);
    }
  }
}

@Component({
  selector: 'app-cloud-control',
  imports: [Icon, Button, TranslocoPipe],
  styles: `
    button {
      position: relative;
    }
    .dot {
      position: absolute;
      right: 3px;
      bottom: 4px;
      width: 10px;
      height: 10px;
      border-radius: 50%;
      border: 2px solid var(--nsd-surface-base);
      background: var(--nsd-text-subdued);
    }
    .ok {
      background: var(--nsd-success-strong);
    }
    .warning {
      background: var(--nsd-danger-strong);
    }
    .pending {
      background: var(--nsd-primary);
    }
    span {
      display: none;
    }
    @media (min-width: 760px) {
      button.nsd-button {
        width: auto;
        padding: 0 12px;
        gap: 6px;
        font-size: 14px;
      }
      span {
        display: inline;
      }
      .dot {
        position: static;
        border: none;
        width: 7px;
        height: 7px;
      }
    }
  `,
  template: ` @let label = 'cloud.title' | transloco;
    @let stateLabel = 'cloud.' + state() | transloco;
    <button
      type="button"
      appButton="tertiary"
      shape="round"
      [title]="label + ' · ' + stateLabel"
      [attr.aria-label]="label + ' · ' + stateLabel"
      (click)="open()"
    >
      <app-icon [path]="icon()" /><i
        class="dot"
        [class.ok]="state() === 'connected'"
        [class.warning]="warning()"
        [class.pending]="state() === 'connecting' || state() === 'syncing'"
      ></i
      ><span>{{ stateLabel }}</span>
    </button>`,
})
export class CloudControl {
  private readonly injector = inject(Injector);
  private readonly translator = inject(Translator);
  private readonly cloud = inject(CloudStore);
  protected state(): string {
    return this.cloud.state();
  }
  protected warning(): boolean {
    return ['offline', 'revoked', 'partial', 'unavailable'].includes(this.state());
  }
  protected icon(): string {
    if (this.warning()) return mdiCloudOffOutline;
    switch (this.cloud.data()?.role) {
      case 'offline':
      case 'revoked':
        return mdiCloudOffOutline;
      case 'leader':
      case 'follower':
      case 'server':
        return mdiCloudCheckOutline;
      default:
        return mdiCloudOutline;
    }
  }
  protected open(): void {
    this.cloud.failed.set(false);
    void this.cloud.refresh();
    void this.injector
      .get(Dialogs)
      .open(CloudDialog, { label: this.translator.translate('cloud.title') });
  }
}

@Component({
  selector: 'app-cloud-dialog',
  imports: [Button, ModalFrame, Icon, TranslocoPipe],
  templateUrl: './cloud-dialog.html',
  styles: `
    .body {
      display: grid;
      gap: 16px;
    }
    .status {
      display: flex;
      align-items: center;
      gap: 10px;
      background: var(--nsd-surface-mid);
      padding: 14px;
      border-radius: var(--nsd-radius-sm);
      color: var(--nsd-text-strong);
    }
    .status app-icon {
      color: var(--nsd-primary);
    }
    dl {
      display: grid;
      grid-template-columns: 1fr fit-content(55%);
      gap: 8px 12px;
      align-items: baseline;
    }
    dd {
      margin: 0;
      text-align: right;
      font-weight: 600;
    }
    @media (width < 768px) {
      button {
        width: 100%;
        min-height: 44px;
      }
    }
    .body {
      overflow-wrap: anywhere;
    }
    .bad {
      color: var(--nsd-danger-strong);
    }
    label {
      display: grid;
      gap: 6px;
    }
    button {
      justify-self: start;
    }
    [role='alert'] {
      color: var(--nsd-danger-strong);
    }
  `,
})
export class CloudDialog {
  protected readonly dialog = inject(DialogRef);
  protected readonly cloud = inject(CloudStore);
  protected readonly api = inject(NexusStatsApi);
  private readonly language = inject(LanguageService);
  protected readonly external = mdiOpenInNew;
  protected readonly icon = mdiCloudOutline;
  protected readonly filled = signal(false);
  protected format(iso: string): string {
    return new Date(iso).toLocaleString(this.language.locale(), {
      dateStyle: 'medium',
      timeStyle: 'short',
    });
  }
  private readonly code = viewChild<ElementRef<HTMLInputElement>>('code');
  protected connect(): void {
    const input = this.code()?.nativeElement;
    if (input) this.pair(input);
  }
  protected pair(field: HTMLInputElement): void {
    const code = field.value.trim();
    if (!code) return;
    field.value = '';
    this.filled.set(false);
    void this.cloud.run(() => this.api.cloudPair(code));
  }
  protected portal(): void {
    void this.cloud.run(() => this.api.cloudPortal());
  }
  protected disconnect(): void {
    void this.cloud.run(() => this.api.cloudDisconnect());
  }
}
