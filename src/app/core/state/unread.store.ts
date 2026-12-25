import { computed, inject, Injectable } from '@angular/core';

import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { apiResource } from './api-resource';

/** Unread activity, shown by the navigation badge. */
@Injectable({ providedIn: 'root' })
export class UnreadStore {
  private readonly api = inject(NexusStatsApi);
  private readonly resource = apiResource<null, number>(async () => {
    const page = await this.api.activity('all', null);
    return page.unread;
  });

  readonly count = computed(() => this.resource.data() ?? 0);

  load(): Promise<void> {
    return this.resource.load(null);
  }

  clear(): void {
    this.resource.set(0);
  }
}
