import { computed, inject, Injectable, linkedSignal, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';

import type { SyncReport } from '../ipc/bindings/SyncReport';
import type { SyncStatus } from '../ipc/bindings/SyncStatus';
import { rejectingWithIpcError } from '../ipc/ipc-error';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { SessionStore } from './session.store';

@Injectable({ providedIn: 'root' })
export class SyncStore {
  private readonly api = inject(NexusStatsApi);
  /** The latest of what the session was loaded with and what was announced since. */
  private readonly latest = linkedSignal<SyncStatus | null>(inject(SessionStore).initialSync);
  private readonly requesting = signal(false);

  readonly status = this.latest.asReadonly();
  readonly running = computed(() => this.requesting() || (this.status()?.running ?? false));
  readonly lastSuccessAt = computed(() => this.status()?.lastSuccessAt ?? null);
  readonly nextSyncAt = computed(() => this.status()?.nextSyncAt ?? null);
  readonly lastError = computed(() => this.status()?.lastError ?? null);

  constructor() {
    this.api.syncStatus$.pipe(takeUntilDestroyed()).subscribe((status) => {
      this.latest.set(status);
    });
  }

  async syncNow(): Promise<SyncReport> {
    this.requesting.set(true);
    try {
      return await rejectingWithIpcError(() => this.api.syncNow());
    } finally {
      this.requesting.set(false);
    }
  }
}
