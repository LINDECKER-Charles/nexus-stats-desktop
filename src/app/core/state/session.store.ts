import { computed, inject, Injectable } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';

import type { Account } from '../ipc/bindings/Account';
import type { Bootstrap } from '../ipc/bindings/Bootstrap';
import type { Profile } from '../ipc/bindings/Profile';
import type { Settings } from '../ipc/bindings/Settings';
import { rejectingWithIpcError, toIpcError } from '../ipc/ipc-error';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { ActiveProfile } from './active-profile';
import { Resource } from './resource';

@Injectable({ providedIn: 'root' })
export class SessionStore {
  private readonly api = inject(NexusStatsApi);
  private readonly active = inject(ActiveProfile);
  private readonly bootstrap = new Resource<null, Bootstrap>(() => this.api.bootstrap());
  /** List being read again, if any. */
  private refreshing: symbol | null = null;

  readonly state = this.bootstrap.state;
  readonly status = this.bootstrap.status;
  readonly error = this.bootstrap.error;
  /** In the order they were added. */
  readonly profiles = computed(() => this.bootstrap.data()?.profiles ?? []);
  readonly profileLimit = computed(() => this.bootstrap.data()?.profileLimit ?? 0);
  readonly canAddProfile = computed(() => this.profiles().length < this.profileLimit());
  /** The one on screen. */
  readonly profile = computed(() => this.profiles().find(({ active }) => active) ?? null);
  readonly account = computed(() => this.profile()?.account ?? null);
  /** Unread activity of the profile on screen, shown by the navigation badge. */
  readonly unread = computed(() => this.profile()?.unreadActivity ?? 0);
  readonly settings = computed(() => this.bootstrap.data()?.settings ?? null);
  readonly appVersion = computed(() => this.bootstrap.data()?.appVersion ?? '');
  readonly isDesktop = computed(() => this.bootstrap.data()?.formFactor !== 'mobile');

  constructor() {
    // Whichever profile changed: the menu counts the unread activity of the others.
    this.api.dataChanged$.pipe(takeUntilDestroyed()).subscribe(() => void this.refreshProfiles());
  }

  /** Never rejects: a failure is reported by `status` and `error`. */
  async load(): Promise<void> {
    await this.bootstrap.load(null);
    this.active.set(this.account()?.memberId ?? null);
  }

  findAccount(query: string): Promise<Account> {
    return rejectingWithIpcError(() => this.api.findAccount(query));
  }

  /** Follows an account and shows it. One that is already followed is only shown. */
  addProfile(memberId: number): Promise<void> {
    return this.changeProfiles(() => this.api.addProfile(memberId));
  }

  activateProfile(memberId: number): Promise<void> {
    return this.changeProfiles(() => this.api.activateProfile(memberId));
  }

  /** Another profile is shown when it was the active one. */
  removeProfile(memberId: number): Promise<void> {
    return this.changeProfiles(() => this.api.removeProfile(memberId));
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

  private async changeProfiles(change: () => Promise<Profile[]>): Promise<void> {
    const profiles = await rejectingWithIpcError(change);
    // Asked before the change, its answer could bring the previous profile back.
    const interrupted = this.refreshing !== null;
    this.refreshing = null;
    this.show(profiles);
    if (interrupted) {
      void this.refreshProfiles();
    }
  }

  private async refreshProfiles(): Promise<void> {
    const request = Symbol('profiles');
    this.refreshing = request;
    try {
      const profiles = await this.api.profiles();
      if (this.refreshing === request) {
        this.show(profiles);
      }
    } catch {
      // The list on screen stays: every page already says when nothing can be read.
    } finally {
      if (this.refreshing === request) {
        this.refreshing = null;
      }
    }
  }

  private show(profiles: Profile[]): void {
    this.patch({ profiles });
    this.active.set(this.account()?.memberId ?? null);
  }

  private patch(changes: Partial<Bootstrap>): void {
    const bootstrap = this.bootstrap.data();
    if (bootstrap) {
      this.bootstrap.set({ ...bootstrap, ...changes });
    }
  }
}
