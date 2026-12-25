import { computed, inject, Injectable } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';

import type { Account } from '../ipc/bindings/Account';
import type { Bootstrap } from '../ipc/bindings/Bootstrap';
import type { Settings } from '../ipc/bindings/Settings';
import { rejectingWithIpcError, toIpcError } from '../ipc/ipc-error';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { AccountEvents } from './account-events';
import { Resource } from './resource';

@Injectable({ providedIn: 'root' })
export class SessionStore {
  private readonly api = inject(NexusStatsApi);
  private readonly accounts = inject(AccountEvents);
  private readonly bootstrap = new Resource<null, Bootstrap>(() => this.api.bootstrap());

  readonly state = this.bootstrap.state;
  readonly status = this.bootstrap.status;
  readonly error = this.bootstrap.error;
  readonly account = computed(() => this.bootstrap.data()?.account ?? null);
  readonly settings = computed(() => this.bootstrap.data()?.settings ?? null);
  readonly initialSync = computed(() => this.bootstrap.data()?.sync ?? null);
  readonly appVersion = computed(() => this.bootstrap.data()?.appVersion ?? '');
  readonly isDesktop = computed(() => this.bootstrap.data()?.formFactor !== 'mobile');

  constructor() {
    this.api.dataChanged$.pipe(takeUntilDestroyed()).subscribe(() => void this.bootstrap.refresh());
  }

  /** Never rejects: a failure is reported by `status` and `error`. */
  load(): Promise<void> {
    return this.bootstrap.load(null);
  }

  findAccount(query: string): Promise<Account> {
    return rejectingWithIpcError(() => this.api.findAccount(query));
  }

  async trackAccount(memberId: number): Promise<Account> {
    const account = await rejectingWithIpcError(() => this.api.trackAccount(memberId));
    this.accounts.notifyChanged();
    this.patch({ account });
    return account;
  }

  async untrackAccount(): Promise<void> {
    await rejectingWithIpcError(() => this.api.untrackAccount());
    this.accounts.notifyChanged();
    this.patch({ account: null });
  }

  /** Merges the changes into the current settings and saves the whole. */
  async updateSettings(changes: Partial<Settings>): Promise<Settings> {
    const current = this.settings();
    if (!current) {
      throw this.error() ?? toIpcError(new Error('settings are not loaded'));
    }
    const settings = await rejectingWithIpcError(() =>
      this.api.updateSettings({ ...current, ...changes }),
    );
    this.patch({ settings });
    return settings;
  }

  sendTestNotification(): Promise<void> {
    return rejectingWithIpcError(() => this.api.sendTestNotification());
  }

  openExternal(url: string): Promise<void> {
    return rejectingWithIpcError(() => this.api.openExternal(url));
  }

  private patch(changes: Partial<Bootstrap>): void {
    const bootstrap = this.bootstrap.data();
    if (bootstrap) {
      this.bootstrap.set({ ...bootstrap, ...changes });
    }
  }
}
