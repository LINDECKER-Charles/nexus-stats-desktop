import { Component, inject, Injectable, Injector, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiDownloadOutline } from '@mdi/js';
import { interval } from 'rxjs';
import { Translator } from '../core/i18n/translator';
import { NexusStatsApi } from '../core/ipc/nexus-stats-api';
import { SessionStore } from '../core/state/session.store';
import { Button } from '../shared/button/button';
import { Dialogs } from '../shared/dialog/dialogs';
import { Icon } from '../shared/icon/icon';
import { Toasts } from '../shared/toast/toasts';

@Injectable({ providedIn: 'root' })
export class UpdateStore {
  private readonly api = inject(NexusStatsApi);
  private readonly injector = inject(Injector);
  private readonly translator = inject(Translator);
  readonly version = signal<string | null>(null);
  readonly busy = signal(false);
  constructor() {
    if (!inject(SessionStore).isDesktop()) return;
    void this.check();
    if (!this.api.previewCloud) {
      interval(6 * 60 * 60 * 1000)
        .pipe(takeUntilDestroyed())
        .subscribe(() => void this.check());
    }
  }
  readonly checking = signal(false);
  readonly failed = signal(false);
  async check(): Promise<void> {
    if (this.busy() || this.checking()) return;
    this.checking.set(true);
    this.failed.set(false);
    try {
      const version = await this.api.updateCheck();
      if (!this.busy()) this.version.set(version);
    } catch {
      // Keep the previous offer during transient outages.
      this.failed.set(true);
    } finally {
      this.checking.set(false);
    }
  }
  async install(version: string): Promise<void> {
    if (this.busy() || this.checking() || version !== this.version()) return;
    const confirmed = await this.injector.get(Dialogs).confirm({
      heading: this.translator.translate('updates.title', { version }),
      message: this.translator.translate('updates.message'),
      confirmLabel: this.translator.translate('updates.install'),
    });
    if (!confirmed || this.busy() || version !== this.version()) return;
    this.busy.set(true);
    const toasts = this.injector.get(Toasts);
    toasts.show(this.translator.translate('updates.busy'));
    try {
      await this.api.updateInstall(version);
      this.version.set(null);
    } catch {
      toasts.show(this.translator.translate('updates.failed'), 'danger');
    } finally {
      this.busy.set(false);
    }
  }
}

@Component({
  selector: 'app-update-control',
  imports: [Icon, Button, TranslocoPipe],
  styles: `
    :host:empty {
      display: none;
    }
    app-icon {
      color: var(--nsd-primary);
    }
    span {
      display: none;
    }
    @media (min-width: 1120px) {
      button.nsd-button {
        width: auto;
        padding: 0 10px;
        gap: 5px;
        font-size: 14px;
      }
      span {
        display: inline;
        color: var(--nsd-primary);
      }
    }
  `,
  template: ` @if (store.version(); as version) {
    @let label =
      store.busy()
        ? ('updates.busy' | transloco)
        : ('updates.title' | transloco: { version: version });
    <button
      type="button"
      appButton="tertiary"
      shape="round"
      [title]="label"
      [attr.aria-label]="label"
      [busy]="store.busy()"
      [blocked]="store.checking()"
      (click)="store.install(version)"
    >
      <app-icon [path]="icon" /><span>{{ 'updates.short' | transloco }}</span>
    </button>
  }`,
})
export class UpdateControl {
  protected readonly store = inject(UpdateStore);
  protected readonly icon = mdiDownloadOutline;
}
