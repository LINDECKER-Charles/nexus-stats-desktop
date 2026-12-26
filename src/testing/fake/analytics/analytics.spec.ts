import { toLocalDay } from '../../../app/core/format/local-day';
import type { Analytics } from '../../../app/core/ipc/bindings/Analytics';
import type { AnalyticsPeriod } from '../../../app/core/ipc/bindings/AnalyticsPeriod';
import type { AnalyticsScope } from '../../../app/core/ipc/bindings/AnalyticsScope';
import { fakeApi, FIRST_PROFILE } from '../../provide-fake-api';
import type { Scenario } from '../scenario';

const NOW = new Date(2026, 2, 10, 15);
const PERIODS: readonly AnalyticsPeriod[] = [
  { type: 'days', count: 1 },
  { type: 'days', count: 7 },
  { type: 'days', count: 30 },
  { type: 'days', count: 90 },
  { type: 'year' },
  { type: 'all' },
];

const ask = (
  scenario: Scenario,
  period: AnalyticsPeriod,
  scope: AnalyticsScope = { type: 'all' },
): Promise<Analytics> =>
  fakeApi({ scenario, now: () => NOW }).analytics(FIRST_PROFILE, { period, scope });

const sum = (values: readonly (number | null)[]) =>
  values.reduce<number>((total, value) => total + (value ?? 0), 0);

describe('sample analytics', () => {
  it.each(['default', 'edge-cases'] as const)('adds up in %s', async (scenario) => {
    for (const period of PERIODS) {
      const { mods, series, summary } = await ask(scenario, period);
      for (const { points } of series) {
        const gained = points.map((point) => point.downloads.gained);
        expect(sum(gained)).toBe(summary.downloads.value);
        expect(sum(points.map((point) => point.endorsements.gained))).toBe(
          summary.endorsements.value,
        );
      }
      expect(sum(mods.map((mod) => mod.downloadsGained))).toBe(summary.downloads.value);
      for (const mod of mods) {
        expect(mod.downloadsGained ?? 0).toBeLessThanOrEqual(mod.downloadsTotal);
        expect(mod.endorsementsGained ?? 0).toBeLessThanOrEqual(mod.endorsementsTotal);
      }
    }
  });

  it('publishes months that agree with the days and the totals', async () => {
    const { account, mods, series } = await ask('default', { type: 'year' });
    const byMonth = series.find(({ granularity }) => granularity === 'month');
    const [current, previous] = [account.monthly.at(-1), account.monthly.at(-2)];
    expect(current?.inProgress).toBe(true);
    // The first reading of March also covers the end of February.
    const shown = byMonth?.points.at(-1)?.downloads.estimated ?? 0;
    expect((current?.downloads ?? 0) / shown).toBeCloseTo(1, 1);
    expect(current?.downloads).toBeLessThan(previous?.downloads ?? 0);
    expect(sum(account.monthly.map((month) => month.downloads))).toBe(
      sum(mods.map((mod) => mod.downloadsTotal)),
    );
    expect(sum(account.monthly.map((month) => month.uniqueDownloads))).toBeLessThanOrEqual(
      account.uniqueDownloads.total,
    );
  });

  it('starts with thirty days of endorsements and no missing day', async () => {
    const { coverage, series, summary } = await ask('first-day', { type: 'days', count: 30 });
    expect(coverage).toMatchObject({ unobservedDays: 0, downloadsFrom: toLocalDay(NOW) });
    expect(summary.endorsements.value).toBeGreaterThan(0);
    expect(summary.downloads.unknown).toBe('firstReading');
    const reasons = series[0]?.points.map((point) => point.downloads.unknown);
    expect(reasons?.at(-1)).toBe('firstReading');
    expect(reasons?.at(-2)).toBe('notObserved');
  });

  it('holds no day against a mod before its release', async () => {
    const { mods } = await ask('default', { type: 'all' });
    const young = mods.find((mod) => mod.ageDays < 60);
    const scope: AnalyticsScope = { type: 'mods', uids: [young?.mod.uid ?? ''] };
    const { coverage, series } = await ask('default', { type: 'days', count: 90 }, scope);
    expect(coverage.unobservedDays).toBeLessThanOrEqual(4);
    expect(series[0]?.points[0]?.downloads.unknown).toBe('notPublished');
  });

  it('shows every oddity in the edge cases', async () => {
    const { account, coverage, mods, series, summary, updates, updatesTotal } = await ask(
      'edge-cases',
      { type: 'days', count: 30 },
    );
    expect(mods.some((mod) => mod.archived)).toBe(true);
    expect(mods.some((mod) => mod.downloadsSince !== null)).toBe(true);
    expect(mods.some((mod) => mod.knownFrom !== null)).toBe(true);
    expect(mods.some((mod) => mod.mod.name.length > 100)).toBe(true);
    expect(coverage.unreadMods).toBeGreaterThan(0);
    expect(summary.endorsements.value).not.toBeNull();
    expect(account.monthlyLoading).toBe(true);
    expect(account.monthly.at(-1)?.inProgress).toBe(true);
    expect(updates.map((update) => update.downloads.unknown)).toContain('tooCloseToRelease');
    expect(updatesTotal).toBe(updates.length);

    const [corrected] = mods;
    const alone = await ask(
      'edge-cases',
      { type: 'days', count: 7 },
      { type: 'mods', uids: [corrected?.mod.uid ?? ''] },
    );
    const days = alone.series[0]?.points ?? [];
    expect(days.some((point) => (point.downloads.gained ?? 0) < 0)).toBe(true);
    expect(series[0]?.points.some((point) => point.downloads.estimated !== null)).toBe(true);
    expect(alone.series[0]?.points[0]?.downloads.unknown).toBe('notObserved');

    const year = await ask('edge-cases', { type: 'year' });
    expect(year.updatesTotal).toBeGreaterThan(year.updates.length);
  });
});
