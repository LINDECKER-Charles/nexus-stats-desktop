import type { DailySummary } from '../../../core/ipc/bindings/DailySummary';
import type { ModDayStats } from '../../../core/ipc/bindings/ModDayStats';
import { compareTotals, splitByActivity } from './day-breakdown';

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
