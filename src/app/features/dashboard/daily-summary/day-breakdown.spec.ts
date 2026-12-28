import type { DailySummary } from '../../../core/ipc/bindings/DailySummary';
import type { ModDayStats } from '../../../core/ipc/bindings/ModDayStats';
import { catchUpsOf, compareAccount, compareTotals, splitByActivity } from './day-breakdown';

function stats(uid: string, downloadsGained: number, endorsementsGained: number): ModDayStats {
  return {
    mod: { uid, name: uid, gameName: '', url: '', thumbnailUrl: null, adultContent: false },
    downloadsGained,
    endorsementsGained,
    downloadsTotal: 10,
    endorsementsTotal: 1,
  };
}

const summary: DailySummary = {
  day: '2026-03-02',
  observed: true,
  downloadsSince: null,
  totals: { downloads: 10, endorsements: 1, activeMods: 2 },
  previousTotals: { downloads: 4, endorsements: 3, activeMods: 2 },
  accountGains: { kudos: 1, profileViews: 40, since: null },
  previousAccountGains: { kudos: 3, profileViews: 25, since: null },
  posts: null,
  platforms: [],
  videos: [],
  mods: [],
  firstDay: '2026-03-01',
  lastDay: '2026-03-02',
};

describe('splitByActivity', () => {
  it('keeps the order and counts a correction downwards as a change', () => {
    const { active, quiet } = splitByActivity([
      stats('a', 5, 0),
      stats('b', 0, 0),
      stats('c', 0, 1),
      stats('d', -2, 0),
    ]);
    expect(active.map(({ mod }) => mod.uid)).toEqual(['a', 'c', 'd']);
    expect(quiet.map(({ mod }) => mod.uid)).toEqual(['b']);
  });
});

describe('compareTotals', () => {
  it('compares two days that were both observed', () => {
    expect(compareTotals(summary)).toEqual({ downloads: 6, endorsements: -2, activeMods: 0 });
    expect(compareTotals({ ...summary, previousTotals: null })).toBeNull();
    expect(compareTotals({ ...summary, observed: false })).toBeNull();
  });
});

describe('compareAccount', () => {
  it('needs the gains of both days', () => {
    expect(compareAccount(summary)).toEqual({ kudos: -2, profileViews: 15 });
    expect(compareAccount({ ...summary, accountGains: null })).toBeNull();
    expect(compareAccount({ ...summary, previousAccountGains: null })).toBeNull();
  });
});

describe('catchUpsOf', () => {
  const since = (day: string | null) => ({ kudos: 1, profileViews: 40, since: day });

  it('says nothing of a day that follows another', () => {
    expect(catchUpsOf(summary, true)).toEqual([]);
    expect(catchUpsOf({ ...summary, accountGains: null }, true)).toEqual([]);
  });

  it('says it once when every counter goes back to the same day', () => {
    const late = { ...summary, downloadsSince: '2026-02-20', accountGains: since('2026-02-20') };
    expect(catchUpsOf(late, true)).toEqual([
      { key: 'summary.everythingSince', since: '2026-02-20' },
    ]);
  });

  it('tells the counters apart otherwise', () => {
    const downloads = { key: 'summary.downloadsSince', since: '2026-02-20' };
    const account = { key: 'summary.accountSince', since: '2026-02-25' };
    const late = { ...summary, downloadsSince: '2026-02-20' };
    expect(catchUpsOf(late, true)).toEqual([downloads]);
    expect(catchUpsOf({ ...late, accountGains: since('2026-02-25') }, true)).toEqual([
      downloads,
      account,
    ]);
    expect(catchUpsOf({ ...summary, accountGains: since('2026-02-25') }, true)).toEqual([account]);
  });
});
