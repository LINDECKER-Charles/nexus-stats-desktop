import { mount, textOf } from '../../../../testing/mount';
import { fakeApi, FIRST_PROFILE } from '../../../../testing/provide-fake-api';
import type { DailySummary } from '../../../core/ipc/bindings/DailySummary';
import { DailySummaryView } from './daily-summary-view';

const api = fakeApi({ now: () => new Date(2026, 2, 10, 15) });

async function show(changes: Partial<DailySummary>) {
  const { today } = await api.dashboard(FIRST_PROFILE);
  const { root } = await mount(DailySummaryView, { summary: { ...today, ...changes } }, api);
  const tiles = [...root.querySelectorAll('app-stat-tile')];
  return {
    account: tiles.slice(3, 5),
    posts: tiles[5],
    since: [...root.querySelectorAll('.since')].map(textOf),
  };
}

describe('DailySummaryView', () => {
  it('compares the kudos and the profile views with the day before', async () => {
    const { account, since } = await show({
      accountGains: { kudos: 2, profileViews: 35, since: null },
      previousAccountGains: { kudos: 0, profileViews: 40, since: null },
    });
    expect(textOf(account[0])).toBe('Kudos 2 +2');
    expect(textOf(account[1])).toMatch(/^Profile views 35 [-−]5$/);
    expect(since).toEqual([]);
  });

  it('says since when they are counted', async () => {
    const { account, since } = await show({
      accountGains: { kudos: 2, profileViews: 35, since: '2026-03-04' },
      previousAccountGains: null,
    });
    expect(textOf(account[0])).toBe('Kudos 2');
    expect(since).toEqual([
      'Kudos and profile views counted since March 4, 2026: the app did not run in between.',
    ]);
  });

  it('gives the reason why they are unknown', async () => {
    const unknown = { accountGains: null, previousAccountGains: null };
    const missed = await show(unknown);
    expect(textOf(missed.account[0])).toBe('Kudos—Not observed');
  });

  it('leaves the posts out until a number is typed', async () => {
    const { posts, since } = await show({ posts: null });
    expect(posts).toBeUndefined();
    expect(since).toEqual([]);
  });

  it('gives the posts gained, their total and the mods left out', async () => {
    const total = { value: 512, unknown: 1 };
    const { posts, since } = await show({
      posts: { total, gain: { amount: 9, since: '2026-03-03' } },
    });
    expect(textOf(posts)).toBe('Posts 9 512 in total 1 mod without a number');
    expect(since).toEqual([
      'Posts counted since March 3, 2026, the day of the number they are compared with.',
    ]);
  });

  it('shows no gain of posts rather than none gained', async () => {
    const total = { value: 512, unknown: 0 };
    const { posts, since } = await show({ posts: { total, gain: null } });
    expect(textOf(posts)).toBe('Posts—No gain typed that day 512 in total');
    expect(since).toEqual([]);
  });

  it('does not take the first day for one that was missed', async () => {
    const { today } = await api.dashboard(FIRST_PROFILE);
    const { account } = await show({ accountGains: null, firstDay: today.day });
    expect(textOf(account[1])).toMatch(/^Profile views—\w/);
    expect(textOf(account[1])).not.toContain('Not observed');
  });
});
