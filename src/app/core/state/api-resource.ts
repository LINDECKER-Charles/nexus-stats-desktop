import { inject } from '@angular/core';
import { takeUntilDestroyed, toObservable } from '@angular/core/rxjs-interop';
import { filter, merge, skip } from 'rxjs';

import { Clock } from '../format/clock';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { ActiveProfile } from './active-profile';
import { Resource } from './resource';

/** A resource holding statistics of the active profile. Call it from an injection context. */
export function apiResource<K, T>(
  loader: (memberId: number, key: K) => Promise<T>,
): Resource<K, T> {
  const profile = inject(ActiveProfile);
  const resource = new Resource((key: K) => loader(profile.require(), key));
  const dataChanged$ = inject(NexusStatsApi).dataChanged$.pipe(
    filter(({ memberId }) => profile.isActive(memberId)),
  );
  // What happened "today" is something else after midnight, even without any new data.
  const dayChanged$ = toObservable(inject(Clock).today).pipe(skip(1));
  merge(
    dataChanged$,
    dayChanged$,
    inject(NexusStatsApi).cloudChanged$.pipe(filter(() => profile.memberId() !== null)),
  )
    .pipe(takeUntilDestroyed())
    .subscribe(() => void resource.refresh());
  profile.changed$.pipe(takeUntilDestroyed()).subscribe(() => {
    resource.reset();
  });
  return resource;
}
