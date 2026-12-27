import { TestBed } from '@angular/core/testing';

import { deferred } from '../../../testing/deferred';
import {
  fakeApi,
  FIRST_PROFILE,
  provideFakeApi,
  SECOND_PROFILE,
} from '../../../testing/provide-fake-api';
import type { AlertRule } from '../ipc/bindings/AlertRule';
import type { Dashboard } from '../ipc/bindings/Dashboard';
import type { Profile } from '../ipc/bindings/Profile';
import type { SyncReport } from '../ipc/bindings/SyncReport';
import { ActivityStore } from './activity.store';
import { AlertsStore } from './alerts.store';
import { DailySummaryStore } from './daily-summary.store';
import { DashboardStore } from './dashboard.store';
import { ModDetailStore } from './mod-detail.store';
import { ModsStore } from './mods.store';
import { SessionStore } from './session.store';
import { SyncStore } from './sync.store';

const REPORT: SyncReport = {
  downloadsGained: 5,
  newEndorsements: 0,
  kudosGained: 0,
  profileViewsGained: 0,
  newMods: 0,
  alertsTriggered: 0,
};

async function setup() {
  const api = fakeApi({ scenario: 'two-profiles' });
  TestBed.configureTestingModule({ providers: [provideFakeApi(api)] });
  const session = TestBed.inject(SessionStore);
  await session.load();
  return { api, session };
}

const flush = () => new Promise((resolve) => setTimeout(resolve, 5));

describe('switching profiles', () => {
  it('forgets everything about the previous one', async () => {
    const { api, session } = await setup();
    const mods = TestBed.inject(ModsStore);
    const detail = TestBed.inject(ModDetailStore);
    const summary = TestBed.inject(DailySummaryStore);
    const activity = TestBed.inject(ActivityStore);
    const today = summary.day();
    await mods.load();
    const uid = mods.data()?.[0]?.uid ?? '';
    await Promise.all([detail.load(uid), summary.load('2026-01-02'), activity.load('alerts')]);
    mods.updateQuery({ game: 'Hollowmere' });

    const requests = vi.spyOn(api, 'mods');
    await session.activateProfile(SECOND_PROFILE);
    for (const store of [mods, detail, summary, activity]) {
      expect(store.status()).toBe('idle');
      expect(store.state().data).toBeNull();
    }
    expect(mods.query().game).toBeNull();
    expect(summary.day()).toBe(today);
    expect(activity.filter()).toBe('all');
    await flush();
    expect(requests).not.toHaveBeenCalled();

    await mods.load();
    expect(requests).toHaveBeenCalledExactlyOnceWith(SECOND_PROFILE);
    expect(mods.data()?.map((mod) => mod.gameName)).toContain('Tidewater Tycoon');
  });

  it('drops an answer that arrives too late', async () => {
    const { api, session } = await setup();
    const store = TestBed.inject(DashboardStore);
    const first = await api.dashboard(FIRST_PROFILE);
    const answer = deferred<Dashboard>();
    vi.spyOn(api, 'dashboard').mockReturnValueOnce(answer.promise);
    const late = store.load();
    await session.activateProfile(SECOND_PROFILE);
    answer.resolve(first);
    await late;
    expect(store.data()).toBeNull();
  });

  it('only listens to the profile on screen, and counts what is unread for the others', async () => {
    const { api, session } = await setup();
    const store = TestBed.inject(DashboardStore);
    const sync = TestBed.inject(SyncStore);
    await store.load();
    const status = sync.status();
    const dashboard = vi.spyOn(api, 'dashboard');
    const profiles = vi.spyOn(api, 'profiles');
    await api.syncNow(SECOND_PROFILE);
    await flush();
    expect(dashboard).not.toHaveBeenCalled();
    expect(sync.status()).toEqual(status);
    expect(profiles).toHaveBeenCalledOnce();
    expect(session.unread()).toBe(5);
    expect(session.profiles()[1]?.unreadActivity).toBe(6);
  });

  it('does not let a list asked before bring the previous one back', async () => {
    const { api, session } = await setup();
    const answer = deferred<Profile[]>();
    const before = await api.profiles();
    const profiles = vi.spyOn(api, 'profiles').mockReturnValueOnce(answer.promise);
    await api.markActivityRead(FIRST_PROFILE);
    await session.activateProfile(SECOND_PROFILE);
    answer.resolve(before);
    await flush();
    expect(session.account()?.memberId).toBe(SECOND_PROFILE);
    // Asked again, or the change that it announced would be lost.
    expect(profiles).toHaveBeenCalledTimes(2);
    expect(session.profiles()[0]?.unreadActivity).toBe(0);
  });

  it('sends a command to the profile it was meant for, and shows nothing of it after', async () => {
    const { api, session } = await setup();
    const alerts = TestBed.inject(AlertsStore);
    await alerts.load();
    const [rule] = alerts.data() ?? [];
    const answer = deferred<AlertRule>();
    const save = vi.spyOn(api, 'saveAlertRule').mockReturnValueOnce(answer.promise);
    const rules = vi.spyOn(api, 'alertRules');
    if (!rule) {
      throw new Error('No rule');
    }
    const saved = alerts.setEnabled(FIRST_PROFILE, rule, false);
    await session.activateProfile(SECOND_PROFILE);
    await alerts.load();
    answer.resolve(rule);
    await saved;
    expect(save).toHaveBeenCalledExactlyOnceWith(FIRST_PROFILE, rule.id, expect.anything());
    expect(rules).toHaveBeenCalledExactlyOnceWith(SECOND_PROFILE);
  });

  it('marks the activity of the right profile as read', async () => {
    const { api, session } = await setup();
    const activity = TestBed.inject(ActivityStore);
    await activity.load();
    const answer = deferred<undefined>();
    const pages = vi.spyOn(api, 'activity');
    vi.spyOn(api, 'markActivityRead').mockReturnValueOnce(answer.promise);
    const marked = activity.markAllRead();
    await session.activateProfile(SECOND_PROFILE);
    answer.resolve(undefined);
    await marked;
    expect(pages).not.toHaveBeenCalled();
    expect(session.unread()).toBe(5);
  });

  it('does not append the next page of the previous one', async () => {
    const { api, session } = await setup();
    const activity = TestBed.inject(ActivityStore);
    await activity.load();
    const next = await api.activity(FIRST_PROFILE, 'all', '20');
    const answer = deferred<typeof next>();
    vi.spyOn(api, 'activity').mockReturnValueOnce(answer.promise);
    const more = activity.loadMore();
    await flush();
    await session.activateProfile(SECOND_PROFILE);
    expect(activity.loadingMore()).toBe(false);
    await activity.load();
    const shown = activity.items();
    answer.resolve(next);
    await more;
    expect(activity.items()).toBe(shown);
  });

  it('keeps the synchronisation of the previous one to itself', async () => {
    const { api, session } = await setup();
    const sync = TestBed.inject(SyncStore);
    const answer = deferred<SyncReport>();
    const start = vi.spyOn(api, 'syncNow').mockReturnValueOnce(answer.promise);
    const pending = sync.syncNow();
    expect(start).toHaveBeenCalledExactlyOnceWith(FIRST_PROFILE);
    expect(sync.running()).toBe(true);
    await session.activateProfile(SECOND_PROFILE);
    expect(sync.running()).toBe(false);
    await sync.syncNow();
    expect(start).toHaveBeenLastCalledWith(SECOND_PROFILE);

    await session.activateProfile(FIRST_PROFILE);
    expect(sync.running()).toBe(true);
    answer.resolve(REPORT);
    await pending;
    expect(sync.running()).toBe(false);
  });

  it('shows another profile when the one on screen is removed', async () => {
    const { session } = await setup();
    const dashboard = TestBed.inject(DashboardStore);
    await dashboard.load();
    await session.removeProfile(FIRST_PROFILE);
    expect(session.account()?.memberId).toBe(SECOND_PROFILE);
    expect(dashboard.status()).toBe('idle');
  });

  it('stays on the same profile when the change fails', async () => {
    const { api, session } = await setup();
    const dashboard = TestBed.inject(DashboardStore);
    await dashboard.load();
    vi.spyOn(api, 'activateProfile').mockRejectedValue({ code: 'storage', message: '' });
    await expect(session.activateProfile(SECOND_PROFILE)).rejects.toMatchObject({
      code: 'storage',
    });
    expect(session.account()?.memberId).toBe(FIRST_PROFILE);
    expect(dashboard.status()).toBe('ready');
  });
});
