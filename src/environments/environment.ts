import { NexusStatsApi } from '../app/core/ipc/nexus-stats-api';
import { TauriNexusStatsApi } from '../app/core/ipc/tauri-nexus-stats-api';
import type { Environment } from './environment.model';

export const environment: Environment = {
  production: true,
  apiProvider: { provide: NexusStatsApi, useClass: TauriNexusStatsApi },
};
