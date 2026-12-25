import { TestBed } from '@angular/core/testing';

import { fakeApi, provideFakeApi } from '../../../testing/provide-fake-api';
import type { FakeOptions } from '../../../testing/fake-nexus-stats-api';
import { ActivityStore } from './activity.store';
import { AlertsStore } from './alerts.store';
import { DailySummaryStore } from './daily-summary.store';
import { DashboardStore } from './dashboard.store';
import { ModsStore } from './mods.store';
import { SessionStore } from './session.store';
import { SyncStore } from './sync.store';
import { UnreadStore } from './unread.store';

function setup(options: FakeOptions = {}) {
  const api = fakeApi(options);
  TestBed.configureTestingModule({ providers: [provideFakeApi(api)] });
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

  it('loads nothing until a screen asks, even when data changes', async () => {
    const api = setup();
    const spy = vi.spyOn(api, 'dashboard');
    const store = TestBed.inject(DashboardStore);
    await api.syncNow();
    await flush();
    expect(spy).not.toHaveBeenCalled();
    expect(store.status()).toBe('idle');
  });

  it('reloads in place when data changes', async () => {
    const api = setup();
    const store = TestBed.inject(DashboardStore);
    await store.load();
    const before = store.data()?.totals.downloads ?? 0;
    await api.syncNow();
    expect(store.status()).toBe('ready');
    await flush();
    expect(store.data()?.totals.downloads).toBeGreaterThan(before);
  });

  it('forgets the statistics of an untracked account', async () => {
    setup();
    const session = TestBed.inject(SessionStore);
    const dashboard = TestBed.inject(DashboardStore);
    await session.load();
    await dashboard.load();
    await session.untrackAccount();
    expect(session.account()).toBeNull();
    expect(dashboard.status()).toBe('idle');
  });

  it('tracks an account found by name', async () => {
    setup({ scenario: 'onboarding' });
    const session = TestBed.inject(SessionStore);
    await session.load();
    const account = await session.findAccount('LanternSmith');
    await session.trackAccount(account.memberId);
    expect(session.account()).toEqual(account);
  });

  it('rejects commands with an IpcError', async () => {
    setup({ scenario: 'onboarding' });
    const session = TestBed.inject(SessionStore);
    await expect(session.findAccount('nobody')).rejects.toMatchObject({ code: 'accountNotFound' });
    await expect(session.findAccount('  ')).rejects.toMatchObject({ code: 'invalidInput' });
  });

  it('saves settings', async () => {
    setup();
    const session = TestBed.inject(SessionStore);
    await session.load();
    await session.updateSettings({ syncIntervalMinutes: 60 });
    expect(session.settings()?.syncIntervalMinutes).toBe(60);
  });

  it('follows the synchronisation status', async () => {
    setup({ scenario: 'offline' });
    const sync = TestBed.inject(SyncStore);
    await expect(sync.syncNow()).rejects.toMatchObject({ code: 'network' });
    expect(sync.running()).toBe(false);
    expect(sync.lastError()?.code).toBe('network');
  });

  it('reloads when the day changes', async () => {
    vi.useFakeTimers({ now: new Date(2026, 2, 15, 23, 59, 50) });
    setup({ latency: 0 });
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
    setup();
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
    setup();
    const store = TestBed.inject(ModsStore);
    await store.load();
    expect(store.games()).toHaveLength(3);
    store.updateQuery({ game: 'Hollowmere', sort: 'name' });
    const names = store.visibleMods().map((mod) => mod.name);
    expect(names).toEqual([...names].sort((left, right) => left.localeCompare(right)));
    expect(names).toHaveLength(3);
  });

  it('appends activity pages and keeps them across a reload', async () => {
    const api = setup();
    const store = TestBed.inject(ActivityStore);
    await store.load();
    expect(store.items()).toHaveLength(20);
    await store.loadMore();
    expect(store.items()).toHaveLength(40);
    await api.syncNow();
    await flush();
    expect(store.items().length).toBeGreaterThanOrEqual(40);
    expect(new Set(store.items().map((item) => item.id)).size).toBe(store.items().length);
  });

  it('shares the unread count and clears it', async () => {
    setup();
    const unread = TestBed.inject(UnreadStore);
    const activity = TestBed.inject(ActivityStore);
    await unread.load();
    expect(unread.count()).toBe(5);
    await activity.load();
    await activity.markAllRead();
    expect(unread.count()).toBe(0);
  });

  it('creates, toggles and deletes alert rules', async () => {
    setup();
    const store = TestBed.inject(AlertsStore);
    await store.load();
    const count = store.data()?.length ?? 0;
    const rule = await store.save(null, {
      modUid: null,
      trigger: { type: 'newEndorsement' },
      enabled: true,
    });
    expect(store.data()).toHaveLength(count + 1);
    await store.setEnabled(rule, false);
    expect(store.data()?.find((item) => item.id === rule.id)?.enabled).toBe(false);
    await store.remove(rule.id);
    expect(store.data()).toHaveLength(count);
    expect(store.saving()).toBe(false);
  });

  it('exposes the failure of the error scenario', async () => {
    setup({ scenario: 'error' });
    const store = TestBed.inject(DashboardStore);
    await store.load();
    expect(store.status()).toBe('error');
    expect(store.error()?.code).toBe('storage');
  });
});
