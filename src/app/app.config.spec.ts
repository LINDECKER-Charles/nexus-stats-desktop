import { ApplicationInitStatus } from '@angular/core';
import { TestBed } from '@angular/core/testing';

import { FakeNexusStatsApi } from '../testing/fake-nexus-stats-api';
import { appConfig } from './app.config';
import { NexusStatsApi } from './core/ipc/nexus-stats-api';
import { SessionStore } from './core/state/session.store';

describe('application configuration', () => {
  it('starts against the double in a browser, session loaded', async () => {
    TestBed.configureTestingModule({ providers: appConfig.providers });
    await TestBed.inject(ApplicationInitStatus).donePromise;

    expect(TestBed.inject(NexusStatsApi)).toBeInstanceOf(FakeNexusStatsApi);
    expect(TestBed.inject(SessionStore).status()).toBe('ready');
  });
});
