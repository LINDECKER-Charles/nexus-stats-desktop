import { computed, inject, Injectable, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';

import type { ModOverview } from '../ipc/bindings/ModOverview';
import type { ModPostsReading } from '../ipc/bindings/ModPostsReading';
import { rejectingWithIpcError } from '../ipc/ipc-error';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { ActiveProfile } from './active-profile';
import { apiResource } from './api-resource';
import { DEFAULT_MOD_QUERY, type ModQuery, queryMods } from './mod-sorting';

@Injectable({ providedIn: 'root' })
export class ModsStore {
  private readonly api = inject(NexusStatsApi);
  private readonly resource = apiResource<null, ModOverview[]>((memberId) =>
    this.api.mods(memberId),
  );
  private readonly criteria = signal<ModQuery>(DEFAULT_MOD_QUERY);

  readonly state = this.resource.state;
  readonly status = this.resource.status;
  readonly data = this.resource.data;
  readonly error = this.resource.error;
  readonly query = this.criteria.asReadonly();
  readonly visibleMods = computed(() => queryMods(this.data() ?? [], this.criteria()));
  /** `null` as long as they are not known. */
  readonly uids = computed<ReadonlySet<string> | null>(() => {
    const mods = this.data();
    return mods && new Set(mods.map((mod) => mod.uid));
  });
  readonly games = computed(() =>
    [...new Set((this.data() ?? []).map((mod) => mod.gameName))].sort((left, right) =>
      left.localeCompare(right),
    ),
  );

  constructor() {
    // A game filter of the previous profile could hide every mod of the next one.
    inject(ActiveProfile)
      .changed$.pipe(takeUntilDestroyed())
      .subscribe(() => {
        this.criteria.set(DEFAULT_MOD_QUERY);
      });
  }

  load(): Promise<void> {
    return this.resource.load(null);
  }

  refresh(): Promise<void> {
    return this.resource.refresh();
  }

  /**
   * Numbers of posts typed today, all or nothing. The caller names the profile that it showed.
   */
  recordPosts(memberId: number, readings: ModPostsReading[]): Promise<void> {
    return rejectingWithIpcError(() => this.api.recordModPosts(memberId, readings));
  }

  updateQuery(changes: Partial<ModQuery>): void {
    this.criteria.update((query) => ({ ...query, ...changes }));
  }
}
