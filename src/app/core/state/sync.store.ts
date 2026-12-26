import { computed, inject, Injectable, linkedSignal, signal, untracked } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';

import type { SyncReport } from '../ipc/bindings/SyncReport';
import type { SyncStatus } from '../ipc/bindings/SyncStatus';
import { rejectingWithIpcError } from '../ipc/ipc-error';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { ActiveProfile } from './active-profile';
import { SessionStore } from './session.store';

/** Synchronisation of the profile on screen. */
@Injectable({ providedIn: 'root' })
export class SyncStore {
  private readonly api = inject(NexusStatsApi);
  private readonly profile = inject(ActiveProfile);
  private readonly session = inject(SessionStore);
  /** What the session knew when the profile was shown, then what was announced since. */
  private readonly latest = linkedSignal<number | null, SyncStatus | null>({
    source: this.profile.memberId,
    computation: () => untracked(this.session.profile)?.sync ?? null,
  });
  /** Profiles whose synchronisation was asked for here, and is not over. */
  private readonly requesting = signal<readonly number[]>([]);

  readonly status = this.latest.asReadonly();
  readonly running = computed(
    () =>
      this.requesting().some((memberId) => memberId === this.profile.memberId()) ||
      (this.status()?.running ?? false),
  );
  readonly lastSuccessAt = computed(() => this.status()?.lastSuccessAt ?? null);
  readonly nextSyncAt = computed(() => this.status()?.nextSyncAt ?? null);
  readonly lastError = computed(() => this.status()?.lastError ?? null);

  constructor() {
    this.api.syncStatus$.pipe(takeUntilDestroyed()).subscribe(({ memberId, status }) => {
      if (this.profile.isActive(memberId)) {
        this.latest.set(status);
      }
    });
  }

  async syncNow(): Promise<SyncReport> {
    const requested = this.profile.require();
    this.requesting.update((members) => [...members, requested]);
    try {
      return await rejectingWithIpcError(() => this.api.syncNow(requested));
    } finally {
      this.requesting.update((members) => members.filter((memberId) => memberId !== requested));
    }
  }
}
