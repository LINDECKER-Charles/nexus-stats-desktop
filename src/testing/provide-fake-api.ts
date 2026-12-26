import type { Provider } from '@angular/core';

import { NexusStatsApi } from '../app/core/ipc/nexus-stats-api';
import { ACCOUNT_SEED } from './fake/catalog';
import { SECOND_ACCOUNT_SEED } from './fake/second-account';
import { FakeNexusStatsApi, type FakeOptions } from './fake-nexus-stats-api';

/** Followed by every scenario but `onboarding`. */
export const FIRST_PROFILE = ACCOUNT_SEED.memberId;
/** Followed by `two-profiles`, where the first one is on screen. */
export const SECOND_PROFILE = SECOND_ACCOUNT_SEED.memberId;

export function provideFakeApi(api: FakeNexusStatsApi): Provider {
  return { provide: NexusStatsApi, useValue: api };
}

export function fakeApi(options: FakeOptions = {}): FakeNexusStatsApi {
  return new FakeNexusStatsApi({ latency: 0, ...options });
}
