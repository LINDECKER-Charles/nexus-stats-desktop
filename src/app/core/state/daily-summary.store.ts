import { inject, Injectable, signal } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';

import { toLocalDay } from '../format/local-day';
import type { DailySummary } from '../ipc/bindings/DailySummary';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { ActiveProfile } from './active-profile';
import { apiResource } from './api-resource';

@Injectable({ providedIn: 'root' })
export class DailySummaryStore {
  private readonly api = inject(NexusStatsApi);
  private readonly resource = apiResource<string, DailySummary>((memberId, day) =>
    this.api.dailySummary(memberId, day),
  );
  private readonly selected = signal(toLocalDay(new Date()));

  readonly state = this.resource.state;
  readonly status = this.resource.status;
  readonly data = this.resource.data;
  readonly error = this.resource.error;
  /** `YYYY-MM-DD` being displayed or loaded. */
  readonly day = this.selected.asReadonly();

  constructor() {
    inject(ActiveProfile)
      .changed$.pipe(takeUntilDestroyed())
      .subscribe(() => {
        this.selected.set(toLocalDay(new Date()));
      });
  }

  /** @param day `YYYY-MM-DD`; today when omitted. */
  load(day: string = toLocalDay(new Date())): Promise<void> {
    this.selected.set(day);
    return this.resource.load(day);
  }

  refresh(): Promise<void> {
    return this.resource.refresh();
  }
}
