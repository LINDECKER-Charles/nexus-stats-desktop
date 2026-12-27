import { inject, Injectable } from '@angular/core';

import type { ModVideos } from '../ipc/bindings/ModVideos';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { apiResource } from './api-resource';

@Injectable({ providedIn: 'root' })
export class ModVideosStore {
  private readonly api = inject(NexusStatsApi);
  private readonly resource = apiResource<string, ModVideos>((memberId, uid) =>
    this.api.modVideos(memberId, uid),
  );

  readonly status = this.resource.status;
  readonly data = this.resource.data;
  readonly error = this.resource.error;

  load(uid: string): Promise<void> {
    return this.resource.load(uid);
  }

  refresh(): Promise<void> {
    return this.resource.refresh();
  }
}
