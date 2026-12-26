import { mount, textOf } from '../../../testing/mount';
import { fakeApi, FIRST_PROFILE } from '../../../testing/provide-fake-api';
import type { Analytics } from '../../core/ipc/bindings/Analytics';
import type { AnalyticsMonth } from '../../core/ipc/bindings/AnalyticsMonth';
import type { AnalyticsScope } from '../../core/ipc/bindings/AnalyticsScope';
import { AccountCounters } from './account/account-counters';
import { MonthlyPanel } from './account/monthly-panel';
import { CoverageNotes } from './coverage-notes';
import { EndorsersPanel } from './endorsers/endorsers-panel';
import { ModsComparison } from './mods-comparison/mods-comparison';
import { AnalyticsSummaryTiles } from './summary/analytics-summary';
import { TrendPanel } from './trend/trend-panel';
import { UpdatesPanel } from './updates/updates-panel';

const api = fakeApi({ now: () => new Date(2026, 2, 10, 15) });

const last = (count: number, scope: AnalyticsScope = { type: 'all' }): Promise<Analytics> =>
  api.analytics(FIRST_PROFILE, { period: { type: 'days', count }, scope });

const click = (root: HTMLElement, label: string) => {
  const buttons = [...root.querySelectorAll('button')];
  buttons.find((button) => textOf(button).startsWith(label))?.click();
};

describe('coverage notes', () => {
  const PERIOD = 'February 9, 2026 to March 10, 2026';

  it('tells that today is left out of the comparison', async () => {
    const { root } = await mount(CoverageNotes, { analytics: await last(30) }, api);
    expect(textOf(root.querySelector('.range'))).toBe(
      `${PERIOD} · compared, today left out, with January 11, 2026 to February 8, 2026`,
    );
  });

  it('tells what stops the figures before the end of the period', async () => {
    const data = await last(30);
    const coverage = { ...data.coverage, readUntil: '2026-03-04', withdrawnOn: '2026-03-06' };
    const { root } = await mount(CoverageNotes, { analytics: { ...data, coverage } }, api);
    const notes = [...root.querySelectorAll('li')].map(textOf);
    expect(notes[0]).toContain('public since March 6, 2026');
    expect(notes[1]).toContain('Last synchronised on March 4, 2026');
  });
});

describe('summary tiles', () => {
  it('tells the days a rate and an average rest on when they are others', async () => {
    const { range, summary } = await last(3);
    const changed = {
      ...summary,
      endorsementRateRange: { first: '2026-03-09', last: '2026-03-10' },
      measuredSince: '2026-02-20',
    };
    const { fixture, root } = await mount(AnalyticsSummaryTiles, { range, summary: changed }, api);
    const details = () => [...root.querySelectorAll('.detail')].map(textOf);
    expect(details()[0]).toBe('Mar 9 to Mar 10');
    expect(details()[1]).toContain('a reading that goes back to Feb 20');
    fixture.componentRef.setInput('summary', { ...changed, endorsementRateRange: range });
    await fixture.whenStable();
    expect(details()[0]).toContain('Over 2 complete days');
  });
});

describe('mods comparison', () => {
  it('tells since when a gain is counted or known, and why a figure is missing', async () => {
    const [first, second, third] = (await last(30)).mods;
    const mods = [
      { ...first, downloadsSince: '2026-01-03', endorsementRate: null, endorsementsGained: null },
      { ...second, knownFrom: '2026-02-20', downloadsSince: null, downloadsPerDay: 0.03 },
      { ...third, knownFrom: '2026-02-10', downloadsSince: null, totalShare: 0.000_02 },
    ];
    const { root } = await mount(ModsComparison, { mods, followedFrom: '2026-02-10' }, api);
    const rows = [...root.querySelectorAll('tbody tr')].map(textOf);
    const rowOf = (name = '') => rows.find((row) => row.includes(name));
    expect(rowOf(first?.mod.name)).toContain('counted since Jan 3');
    expect(rowOf(first?.mod.name)).toContain('Not enough downloads');
    expect(rowOf(first?.mod.name)).toContain('Endorsements not read yet');
    expect(rowOf(second?.mod.name)).toContain('known since Feb 20');
    expect(rowOf(second?.mod.name)).toContain('< 0.1');
    // Every mod is known from that day: the notes at the top say it once.
    expect(rowOf(third?.mod.name)).not.toContain('since');
    expect(rowOf(third?.mod.name)).toContain('< 0.01%');
  });
});

describe('endorsers', () => {
  it('only counts members of several mods when there are several', async () => {
    const { endorsers } = await last(30);
    const inputs = { stats: { ...endorsers, top: [] }, severalMods: false };
    const { fixture, root } = await mount(EndorsersPanel, inputs, api);
    expect(root.querySelectorAll('app-stat-tile')).toHaveLength(1);
    expect(textOf(root)).not.toContain('several');
    fixture.componentRef.setInput('severalMods', true);
    await fixture.whenStable();
    expect(root.querySelectorAll('app-stat-tile')).toHaveLength(2);
  });
});

describe('updates', () => {
  it('tells how many of them are shown when the list is cut', async () => {
    const [update] = (await last(90)).updates;
    const updates = Array.from({ length: 20 }, () => update);
    const { fixture, root } = await mount(UpdatesPanel, { updates, total: 27 }, api);
    document.body.append(root);
    click(root, 'Show the 20 most recent of 27');
    await fixture.whenStable();
    expect(root.querySelectorAll('app-update-row')).toHaveLength(20);
    expect(textOf(root.querySelector('.cut'))).toBe('The 20 most recent of 27 updates.');
    expect(document.activeElement?.tagName).toBe('H2');
    root.remove();
  });
});

describe('account', () => {
  it('dates a counter that is not known from the first day', async () => {
    const { account, series } = await last(30);
    const kudos = { ...account.kudos, from: '2026-03-01' };
    const inputs = { account: { ...account, kudos }, series };
    const { root } = await mount(AccountCounters, inputs, api);
    const tiles = [...root.querySelectorAll('app-stat-tile')].map(textOf);
    expect(tiles.map((tile) => tile.includes('known since Mar 1'))).toEqual([false, true, false]);
  });

  it('tells a month without enough downloads from a month nobody looked at', async () => {
    const month: AnalyticsMonth = {
      year: 2026,
      month: 1,
      downloads: 38,
      uniqueDownloads: 30,
      uniqueShare: null,
      inProgress: false,
    };
    const { fixture, root } = await mount(MonthlyPanel, { months: [month], loading: true }, api);
    click(root, 'Unique share');
    await fixture.whenStable();
    expect(root.querySelector('.bar')?.getAttribute('aria-label')).toBe(
      'Jan 2026, Not enough downloads',
    );
    fixture.componentRef.setInput('months', []);
    await fixture.whenStable();
    expect(textOf(root)).toContain('Months are being read');
  });
});

describe('a trend without any value', () => {
  const messageOf = async (reason: string, inProgress: boolean) => {
    const { series } = await last(7);
    const [days] = series;
    const points = (days?.points ?? []).map((point) => ({
      ...point,
      inProgress,
      downloads: { ...point.downloads, gained: null, estimated: null, unknown: reason },
    }));
    const inputs = { heading: 'x', metrics: ['downloads'], series: [{ ...days, points }] };
    const { root } = await mount(TrendPanel, inputs, api);
    return textOf(root.querySelector('app-empty-state'));
  };

  it.each([
    ['notObserved', false, 'Choose a more recent period.'],
    ['notObserved', true, 'Not read over this period'],
    ['withdrawn', false, 'No longer public on those days'],
    ['firstReading', true, 'from the second day of tracking'],
  ])('only advises another period when it helps: %s', async (reason, inProgress, message) => {
    expect(await messageOf(reason, inProgress)).toContain(message);
  });
});
