import { inject, Injectable } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { filter } from 'rxjs';

import type { SocialOverview } from '../ipc/bindings/SocialOverview';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { Resource } from './resource';

/**
 * Social accounts of any profile followed, unlike `SocialStore`: the settings list them all. To be
 * provided by the component that shows one of them.
 */
@Injectable()
export class ProfileSocial {
  private readonly api = inject(NexusStatsApi);
  private readonly resource = new Resource<number, SocialOverview>((memberId) =>
    this.api.socialOverview(memberId),
  );
  private memberId: number | null = null;

  readonly data = this.resource.data;
  readonly error = this.resource.error;

  constructor() {
    this.api.dataChanged$
      .pipe(
        filter(({ memberId }) => memberId === this.memberId),
        takeUntilDestroyed(),
      )
      .subscribe(() => void this.resource.refresh());
  }

  load(memberId: number): Promise<void> {
    this.memberId = memberId;
    return this.resource.load(memberId);
  }

  refresh(): Promise<void> {
    return this.resource.refresh();
  }
}
