import { inject, Injectable } from '@angular/core';

import type { ModDetail } from '../ipc/bindings/ModDetail';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { apiResource } from './api-resource';

@Injectable({ providedIn: 'root' })
export class ModDetailStore {
  private readonly api = inject(NexusStatsApi);
  private readonly resource = apiResource<string, ModDetail>((memberId, uid) =>
    this.api.modDetail(memberId, uid),
  );

  readonly state = this.resource.state;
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
