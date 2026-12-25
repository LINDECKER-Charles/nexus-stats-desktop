import { TestBed } from '@angular/core/testing';

import { deferred } from '../../../testing/deferred';
import { fakeApi, provideFakeApi } from '../../../testing/provide-fake-api';
import type { Analytics } from '../ipc/bindings/Analytics';
import { AccountEvents } from './account-events';
import { AnalyticsStore } from './analytics.store';

function setup() {
  const api = fakeApi();
  const analytics = vi.spyOn(api, 'analytics');
  TestBed.configureTestingModule({ providers: [provideFakeApi(api)] });
  return { api, analytics, store: TestBed.inject(AnalyticsStore) };
}

describe('AnalyticsStore', () => {
  it('asks once per question', async () => {
    const { analytics, store } = setup();
    await store.load();
    expect(analytics).toHaveBeenCalledOnce();
    await store.update({ period: { type: 'year' } });
    expect(analytics).toHaveBeenCalledTimes(2);
    expect(analytics).toHaveBeenLastCalledWith({
      period: { type: 'year' },
      scope: { type: 'all' },
    });
  });

  it('keeps the previous figures until the next ones arrive', async () => {
    const { analytics, store } = setup();
    await store.load();
    const before = store.data();
    expect(before?.range).toBeDefined();

    const answer = deferred<Analytics>();
    analytics.mockReturnValueOnce(answer.promise);
    const update = store.update({ period: { type: 'days', count: 7 } });
    expect(store.loading()).toBe(true);
    expect(store.data()).toBe(before);

    answer.reject({ code: 'storage', message: '' });
    await update;
    expect(store.data()).toBeNull();
    expect(store.error()?.code).toBe('storage');
    // The filters still need the days and the names of the mods.
    expect(store.range()).toEqual(before?.range);
    const [mod] = before?.mods ?? [];
    expect(store.findMod(mod?.mod.uid)).toEqual(mod?.mod);
  });

  it('forgets everything when the account changes', async () => {
    const { store } = setup();
    await store.update({ scope: { type: 'mods', uids: ['x'] } });
    expect(store.data()).not.toBeNull();
    TestBed.inject(AccountEvents).notifyChanged();
    // Nothing is read before the next load starts, as when no page shows these figures.
    const load = store.load();
    expect(store.data()).toBeNull();
    expect(store.range()).toBeNull();
    expect(store.query().scope).toEqual({ type: 'all' });
    await load;
  });
});
