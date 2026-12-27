import { inject, Injectable } from '@angular/core';

import type { VideosOverview } from '../ipc/bindings/VideosOverview';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { apiResource } from './api-resource';

/** Channels and followed videos of the profile on screen. */
@Injectable({ providedIn: 'root' })
export class VideosStore {
  private readonly api = inject(NexusStatsApi);
  private readonly resource = apiResource<null, VideosOverview>((memberId) =>
    this.api.videos(memberId),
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
