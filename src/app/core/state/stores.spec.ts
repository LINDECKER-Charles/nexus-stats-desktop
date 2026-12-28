import { TestBed } from '@angular/core/testing';

import { fakeApi, FIRST_PROFILE, provideFakeApi } from '../../../testing/provide-fake-api';
import type { FakeOptions } from '../../../testing/fake-nexus-stats-api';
import { ActivityStore } from './activity.store';
import { AlertsStore } from './alerts.store';
import { DailySummaryStore } from './daily-summary.store';
import { DashboardStore } from './dashboard.store';
import { ModsStore } from './mods.store';
import { SessionStore } from './session.store';
import { SyncStore } from './sync.store';

import { VideosStore } from './videos.store';
import { VideoHistoryStore } from './video-history.store';
import { VideoLibraryStore } from './video-library.store';
import { AnalyticsStore } from './analytics.store';
import { PlatformsStore } from './platforms.store';
import { ModVideosStore } from './mod-videos.store';
async function setup(options: FakeOptions = {}) {
  const api = fakeApi(options);
  TestBed.configureTestingModule({ providers: [provideFakeApi(api)] });
  await TestBed.inject(SessionStore).load();
  return api;
}

const flush = () => new Promise((resolve) => setTimeout(resolve, 5));

describe('stores', () => {
  beforeEach(() => {
    vi.useFakeTimers({ toFake: ['Date'], now: new Date(2026, 2, 15, 18, 0) });
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('reloads video statistics, libraries, permissions, history and analytics after imports', async () => {
    const api = await setup();
    const reads = [
      vi.spyOn(api, 'videos'),
      vi.spyOn(api, 'videoHistory'),
      vi.spyOn(api, 'videoLibrary'),
      vi.spyOn(api, 'analytics'),
      vi.spyOn(api, 'platformAccess'),
      vi.spyOn(api, 'modVideos'),
    ];
    await Promise.all([
      TestBed.inject(VideosStore).load(),
      TestBed.inject(VideoHistoryStore).load(1),
      TestBed.inject(VideoLibraryStore).load(),
      TestBed.inject(AnalyticsStore).load(),
      TestBed.inject(PlatformsStore).load(),
      TestBed.inject(ModVideosStore).load('demo'),
    ]);
    api.cloudChanged$.next();
    await flush();
    for (const read of reads) expect(read).toHaveBeenCalledTimes(2);
  });
  it('refreshes shared settings and active data after a cloud import', async () => {
    const api = await setup();
    const session = TestBed.inject(SessionStore);
    const dashboard = TestBed.inject(DashboardStore);
    await dashboard.load();
    const read = vi.spyOn(api, 'dashboard');
    const snapshot = await api.bootstrap();
    vi.spyOn(api, 'bootstrap').mockResolvedValue({
      ...snapshot,
      settings: { ...snapshot.settings, syncIntervalMinutes: 120, language: 'fr' },
    });
    api.cloudChanged$.next();
    await session.whenCloudApplied();
    expect(session.settings()?.syncIntervalMinutes).toBe(120);
    expect(session.settings()?.language).toBe(snapshot.settings.language);
    expect(read).toHaveBeenCalledWith(FIRST_PROFILE);
  });

  it('loads nothing until a screen asks, even when data changes', async () => {
    const api = await setup();
    const spy = vi.spyOn(api, 'dashboard');
    const store = TestBed.inject(DashboardStore);
    await api.syncNow(FIRST_PROFILE);
    await flush();
    expect(spy).not.toHaveBeenCalled();
    expect(store.status()).toBe('idle');
  });

  it('reloads in place when data changes', async () => {
    const api = await setup();
    const store = TestBed.inject(DashboardStore);
    await store.load();
    const before = store.data()?.totals.downloads ?? 0;
    await api.syncNow(FIRST_PROFILE);
    expect(store.status()).toBe('ready');
    await flush();
    expect(store.data()?.totals.downloads).toBeGreaterThan(before);
  });

  it('forgets the statistics of the last profile once removed', async () => {
    await setup();
    const session = TestBed.inject(SessionStore);
    const dashboard = TestBed.inject(DashboardStore);
    await dashboard.load();
    await session.removeProfile(FIRST_PROFILE);
    expect(session.account()).toBeNull();
    expect(dashboard.status()).toBe('idle');
  });

  it('follows an account found by name', async () => {
    await setup({ scenario: 'onboarding' });
    const session = TestBed.inject(SessionStore);
    const account = await session.findAccount('LanternSmith');
    await session.addProfile(account.memberId);
    // The first synchronisation, which goes on, may have counted new profile views.
    const profileViews = session.account()?.profileViews;
    expect(session.account()).toEqual({ ...account, profileViews });
  });

  it('rejects commands with an IpcError', async () => {
    await setup({ scenario: 'onboarding' });
    const session = TestBed.inject(SessionStore);
    await expect(session.findAccount('nobody')).rejects.toMatchObject({ code: 'accountNotFound' });
    await expect(session.findAccount('  ')).rejects.toMatchObject({ code: 'invalidInput' });
  });

  it('saves settings', async () => {
    await setup();
    const session = TestBed.inject(SessionStore);
    await session.updateSettings({ syncIntervalMinutes: 60 });
    expect(session.settings()?.syncIntervalMinutes).toBe(60);
  });

  it('follows the synchronisation status', async () => {
    await setup({ scenario: 'offline' });
    const sync = TestBed.inject(SyncStore);
    await expect(sync.syncNow()).rejects.toMatchObject({ code: 'network' });
    expect(sync.running()).toBe(false);
    expect(sync.lastError()?.code).toBe('network');
  });

  it('reloads when the day changes', async () => {
    vi.useFakeTimers({ now: new Date(2026, 2, 15, 23, 59, 50) });
    const ready = setup({ latency: 0 });
    await vi.advanceTimersByTimeAsync(10);
    await ready;
    const store = TestBed.inject(DashboardStore);
    void store.load();
    await vi.advanceTimersByTimeAsync(1_000);
    expect(store.data()?.today.day).toBe('2026-03-15');

    await vi.advanceTimersByTimeAsync(60_000);
    TestBed.tick();
    await vi.advanceTimersByTimeAsync(1_000);
    expect(store.data()?.today.day).toBe('2026-03-16');
  });

  it('knows whether downloads were read that day', async () => {
    await setup();
    const dashboard = TestBed.inject(DashboardStore);
    const summary = TestBed.inject(DailySummaryStore);
    await dashboard.load();
    expect(dashboard.data()?.today.observed).toBe(true);
    const gap = dashboard.data()?.history.find((point) => point.downloads === null);
    await summary.load(gap?.day);
    expect(summary.day()).toBe(gap?.day);
    expect(summary.data()?.observed).toBe(false);
  });

  it('filters and sorts mods', async () => {
    await setup();
    const store = TestBed.inject(ModsStore);
    await store.load();
    expect(store.games()).toHaveLength(3);
    store.updateQuery({ game: 'Hollowmere', sort: 'name' });
    const names = store.visibleMods().map((mod) => mod.name);
    expect(names).toEqual([...names].sort((left, right) => left.localeCompare(right)));
    expect(names).toHaveLength(3);
  });

  it('appends activity pages and keeps them across a reload', async () => {
    const api = await setup();
    const store = TestBed.inject(ActivityStore);
    await store.load();
    expect(store.items()).toHaveLength(20);
    await store.loadMore();
    expect(store.items()).toHaveLength(40);
    await api.syncNow(FIRST_PROFILE);
    await flush();
    expect(store.items().length).toBeGreaterThanOrEqual(40);
    expect(new Set(store.items().map((item) => item.id)).size).toBe(store.items().length);
  });

  it('shares the unread count and clears it', async () => {
    await setup();
    const session = TestBed.inject(SessionStore);
    const activity = TestBed.inject(ActivityStore);
    expect(session.unread()).toBe(5);
    await activity.load();
    await activity.markAllRead();
    await flush();
    expect(session.unread()).toBe(0);
  });

  it('creates, toggles and deletes alert rules', async () => {
    await setup();
    const store = TestBed.inject(AlertsStore);
    await store.load();
    const count = store.data()?.length ?? 0;
    const rule = await store.save(FIRST_PROFILE, null, {
      modUid: null,
      trigger: { type: 'newEndorsement' },
      enabled: true,
    });
    expect(store.data()).toHaveLength(count + 1);
    await store.setEnabled(FIRST_PROFILE, rule, false);
    expect(store.data()?.find((item) => item.id === rule.id)?.enabled).toBe(false);
    await store.remove(FIRST_PROFILE, rule.id);
    expect(store.data()).toHaveLength(count);
    expect(store.saving()).toBe(false);
  });

  it('exposes the failure of the error scenario', async () => {
    await setup({ scenario: 'error' });
    const store = TestBed.inject(DashboardStore);
    await store.load();
    expect(store.status()).toBe('error');
    expect(store.error()?.code).toBe('storage');
  });
});
