import type { Provider } from '@angular/core';

import { NexusStatsApi } from '../app/core/ipc/nexus-stats-api';
import { FakeNexusStatsApi, type FakeOptions } from './fake-nexus-stats-api';

export function provideFakeApi(api: FakeNexusStatsApi): Provider {
  return { provide: NexusStatsApi, useValue: api };
}

export function fakeApi(options: FakeOptions = {}): FakeNexusStatsApi {
  return new FakeNexusStatsApi({ latency: 0, ...options });
}
