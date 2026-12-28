import { computed, inject, Injectable } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { merge } from 'rxjs';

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
  /** Last change asked for. They run one at a time: the core and the screen end on the same. */
  private changes: Promise<void> = Promise.resolve();
  /** List being read again, if any. */
  private refreshing: symbol | null = null;
  /** Counts the events: a list asked for before one of them may already be out of date. */
  private events = 0;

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
    merge(this.api.dataChanged$, this.api.syncStatus$)
      .pipe(takeUntilDestroyed())
      .subscribe(() => this.events++);
    this.api.cloudChanged$.pipe(takeUntilDestroyed()).subscribe(() => {
      this.events++;
      this.changes = this.changes.then(() => this.importCloud()).catch(() => undefined);
    });
    // Whichever profile changed: the menu counts the unread activity of the others.
    this.api.dataChanged$.pipe(takeUntilDestroyed()).subscribe(() => void this.refreshProfiles());
  }

  whenCloudApplied(): Promise<void> {
    return this.changes;
  }

  /** Read only the shared setting. A local save in flight takes precedence. */
  private async importCloud(): Promise<void> {
    const before = this.settings();
    const snapshot = await this.api.bootstrap();
    if (this.settings() === before && before) {
      this.patch({
        settings: { ...before, syncIntervalMinutes: snapshot.settings.syncIntervalMinutes },
      });
    }
    this.refreshing = null;
    this.show(snapshot.profiles);
  }

  /** Never rejects: a failure is reported by `status` and `error`. */
  async load(): Promise<void> {
    await this.bootstrap.load(null);
    this.active.set(this.account()?.memberId ?? null);
  }

  findAccount(query: string): Promise<Account> {
    return rejectingWithIpcError(() => this.api.findAccount(query));
  }

  /** Follows an account and shows it, before its first synchronisation. */
  async addProfile(memberId: number): Promise<void> {
    // It waits for the network, which must not hold the other changes back. The list is read in
    // turn: the one it answers may be older than a change made meanwhile.
    await rejectingWithIpcError(() => this.api.addProfile(memberId));
    await this.changeProfiles(() => this.api.profiles());
  }

  /** Does nothing when it is already shown once the changes asked for before are made. */
  activateProfile(memberId: number): Promise<void> {
    return this.changeProfiles(() =>
      this.active.isActive(memberId) ? null : this.api.activateProfile(memberId),
    );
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

  /** @param change gives the new list, or `null` when there is nothing to do. */
  private changeProfiles(change: () => Promise<Profile[]> | null): Promise<void> {
    const made = this.changes.then(() => this.apply(change));
    this.changes = made.catch(() => undefined);
    return made;
  }

  private async apply(change: () => Promise<Profile[]> | null): Promise<void> {
    const { events } = this;
    const profiles = await rejectingWithIpcError(async () => change());
    if (!profiles) {
      return;
    }
    // Asked before the change, its answer could bring the previous profile back.
    const interrupted = this.refreshing !== null;
    this.refreshing = null;
    this.show(profiles);
    if (interrupted || events !== this.events) {
      void this.refreshProfiles();
    }
  }

  private async refreshProfiles(): Promise<void> {
    const request = Symbol('profiles');
    this.refreshing = request;
    const { events } = this;
    try {
      const profiles = await this.api.profiles();
      if (this.refreshing === request) {
        this.show(profiles);
        if (events !== this.events) {
          void this.refreshProfiles();
        }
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
