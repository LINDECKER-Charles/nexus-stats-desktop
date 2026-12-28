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
  template: ` <button
    type="button"
    appButton="tertiary"
    shape="round"
    [title]="'cloud.title' | transloco"
    [attr.aria-label]="'cloud.title' | transloco"
    (click)="open()"
  >
    <app-icon [path]="icon()" />
  </button>`,
})
export class CloudControl {
  private readonly injector = inject(Injector);
  private readonly translator = inject(Translator);
  private readonly cloud = inject(CloudStore);
  protected icon(): string {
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
