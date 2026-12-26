import { computed, inject, Injectable, linkedSignal, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';

import type { Analytics } from '../ipc/bindings/Analytics';
import type { AnalyticsQuery } from '../ipc/bindings/AnalyticsQuery';
import type { ModRef } from '../ipc/bindings/ModRef';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { ActiveProfile } from './active-profile';
import { apiResource } from './api-resource';
import { ModsStore } from './mods.store';
import type { ResourceState } from './resource';

const DEFAULT_QUERY: AnalyticsQuery = {
  period: { type: 'days', count: 30 },
  scope: { type: 'all' },
};

interface Shown {
  readonly data: Analytics | null;
  /** Survives a failure: the days and the mods last seen can still be named. */
  readonly lastKnown: Analytics | null;
}

const NOTHING: Shown = { data: null, lastKnown: null };

/**
 * Figures of the period and of the mods chosen. The choice outlives the page, which keeps the period
 * and starts again from all the mods.
 */
@Injectable({ providedIn: 'root' })
export class AnalyticsStore {
  private readonly api = inject(NexusStatsApi);
  private readonly mods = inject(ModsStore);
  // Keyed by text: two equal queries are the same request.
  private readonly resource = apiResource<string, Analytics>((memberId, key) =>
    this.api.analytics(memberId, JSON.parse(key) as AnalyticsQuery),
  );
  private readonly criteria = signal(DEFAULT_QUERY);

  readonly query = this.criteria.asReadonly();
  readonly error = this.resource.error;
  /** Another period or other mods were asked for: `data` still answers the previous question. */
  readonly loading = computed(() => this.resource.status() === 'loading');
  private readonly shown = linkedSignal<ResourceState<Analytics>, Shown>({
    source: this.resource.state,
    computation: ({ status, data }, previous) => ({
      data: status === 'loading' ? (previous?.value.data ?? null) : data,
      lastKnown: data ?? previous?.value.lastKnown ?? null,
    }),
  });
  readonly data = computed(() => this.shown().data);
  /** The days last seen, even after a failure. */
  readonly range = computed(() => this.shown().lastKnown?.range ?? null);

  constructor() {
    // The mods of the previous profile mean nothing for the next one.
    inject(ActiveProfile)
      .changed$.pipe(takeUntilDestroyed())
      .subscribe(() => {
        this.criteria.set(DEFAULT_QUERY);
        // Computed only when read: without this, a page opened later would start from the figures
        // of the previous profile.
        this.shown.set(NOTHING);
      });
  }

  /** A mod by its uid, even when it is no longer public. */
  findMod(uid: string | undefined): ModRef | undefined {
    const analysed = this.shown().lastKnown?.mods.find(({ mod }) => mod.uid === uid);
    return analysed?.mod ?? this.mods.data()?.find((mod) => mod.uid === uid);
  }

  load(): Promise<void> {
    return this.resource.load(JSON.stringify(this.criteria()));
  }

  update(changes: Partial<AnalyticsQuery>): Promise<void> {
    this.criteria.update((query) => ({ ...query, ...changes }));
    return this.load();
  }
}
