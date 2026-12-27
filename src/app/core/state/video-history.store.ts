import { inject, Injectable } from '@angular/core';

import type { VideoHistory } from '../ipc/bindings/VideoHistory';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { apiResource } from './api-resource';

/** One followed video, day after day. */
@Injectable({ providedIn: 'root' })
export class VideoHistoryStore {
  private readonly api = inject(NexusStatsApi);
  private readonly resource = apiResource<number, VideoHistory>((memberId, id) =>
    this.api.videoHistory(memberId, id),
  );

  readonly status = this.resource.status;
  readonly data = this.resource.data;
  readonly error = this.resource.error;

  load(id: number): Promise<void> {
    return this.resource.load(id);
  }

  refresh(): Promise<void> {
    return this.resource.refresh();
  }
}
