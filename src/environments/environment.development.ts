import { isTauri } from '@tauri-apps/api/core';

import { NexusStatsApi } from '../app/core/ipc/nexus-stats-api';
import { TauriNexusStatsApi } from '../app/core/ipc/tauri-nexus-stats-api';
import { FakeNexusStatsApi } from '../testing/fake-nexus-stats-api';
import { selectScenario } from '../testing/fake/scenario';
import type { Environment } from './environment.model';

/** In a plain browser there is no Rust core: the in-memory double takes its place. */
export const environment: Environment = {
  production: false,
  apiProvider: {
    provide: NexusStatsApi,
    useFactory: (): NexusStatsApi =>
      isTauri()
        ? new TauriNexusStatsApi()
        : new FakeNexusStatsApi({
            scenario: selectScenario(window.location.search, window.sessionStorage),
          }),
  },
};
