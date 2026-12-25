import { inject } from '@angular/core';
import { takeUntilDestroyed, toObservable } from '@angular/core/rxjs-interop';
import { merge, skip } from 'rxjs';

import { Clock } from '../format/clock';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { AccountEvents } from './account-events';
import { Resource } from './resource';

/** A resource holding statistics of the tracked account. Call it from an injection context. */
export function apiResource<K, T>(loader: (key: K) => Promise<T>): Resource<K, T> {
  const resource = new Resource(loader);
  // What happened "today" is something else after midnight, even without any new data.
  const dayChanged$ = toObservable(inject(Clock).today).pipe(skip(1));
  merge(inject(NexusStatsApi).dataChanged$, dayChanged$)
    .pipe(takeUntilDestroyed())
    .subscribe(() => void resource.refresh());
  inject(AccountEvents)
    .changed$.pipe(takeUntilDestroyed())
    .subscribe(() => {
      resource.reset();
    });
  return resource;
}
