import { inject, Injectable } from '@angular/core';

import type { Dashboard } from '../ipc/bindings/Dashboard';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { apiResource } from './api-resource';

@Injectable({ providedIn: 'root' })
export class DashboardStore {
  private readonly api = inject(NexusStatsApi);
  private readonly resource = apiResource<null, Dashboard>((memberId) =>
    this.api.dashboard(memberId),
  );

  readonly state = this.resource.state;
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
