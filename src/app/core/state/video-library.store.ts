import { inject, Injectable } from '@angular/core';

import type { Video } from '../ipc/bindings/Video';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { apiResource } from './api-resource';

/** Every video of the channels, followed or not, for the page where they are picked. */
@Injectable({ providedIn: 'root' })
export class VideoLibraryStore {
  private readonly api = inject(NexusStatsApi);
  private readonly resource = apiResource<null, Video[]>((memberId) =>
    this.api.videoLibrary(memberId),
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
