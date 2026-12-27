import { inject, Injectable } from '@angular/core';

import type { SocialOverview } from '../ipc/bindings/SocialOverview';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { apiResource } from './api-resource';

/** Videos and social accounts of the profile on screen. */
@Injectable({ providedIn: 'root' })
export class SocialStore {
  private readonly api = inject(NexusStatsApi);
  private readonly resource = apiResource<null, SocialOverview>((memberId) =>
    this.api.socialOverview(memberId),
  );

  readonly status = this.resource.status;
  readonly data = this.resource.data;
  readonly error = this.resource.error;

  load(): Promise<void> {
    return this.resource.load(null);
  }

  refresh(): Promise<void> {
    return this.resource.refresh();
  }
}
