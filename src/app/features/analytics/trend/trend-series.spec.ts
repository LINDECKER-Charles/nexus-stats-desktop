import type { AnalyticsSeries } from '../../../core/ipc/bindings/AnalyticsSeries';
import type { ModEvent } from '../../../core/ipc/bindings/ModEvent';
import type { PointGain } from '../../../core/ipc/bindings/PointGain';
import type { SeriesPoint } from '../../../core/ipc/bindings/SeriesPoint';
import { type TrendLabels, trendPoints } from './trend-series';

const gain = (changes: Partial<PointGain> = {}): PointGain => ({
  gained: 5,
  unknown: null,
  cumulative: 12,
  estimated: null,
  since: null,
  incomplete: false,
  ...changes,
});

function series(downloads: PointGain, inProgress = false): AnalyticsSeries {
  const point: SeriesPoint = {
    range: { first: '2026-03-02', last: '2026-03-08' },
    inProgress,
    downloads,
    endorsements: gain(),
    uniqueDownloads: gain(),
    kudos: gain(),
    profileViews: gain(),
  };
  return { granularity: 'week', points: [point] };
}

const event = (day: string, kind: ModEvent['kind'], modName = 'a'): ModEvent => ({
  day,
  modUid: modName,
  modName,
  kind,
  version: null,
});

const labels: TrendLabels = {
  axis: ({ first }) => first,
  title: ({ last }) => last,
  event: ({ kind, modName }) => `${kind} ${modName}`,
  moreEvents: (count) => `+${count}`,
  since: (gained, day) => `${gained} since ${day}`,
  read: (gained) => `${gained} read`,
  unknown: (reason) => reason,
  inProgress: 'in progress',
  incomplete: 'incomplete',
};

describe('trendPoints', () => {
  it('draws a gain, or what was gained so far', () => {
    const [step] = trendPoints(series(gain()), 'downloads', 'gain', [], labels);
    expect(step).toMatchObject({ label: '2026-03-02', value: 5, estimated: false, notes: [] });
    const [sum] = trendPoints(series(gain()), 'downloads', 'total', [], labels);
    expect(sum?.value).toBe(12);
  });

  it('never draws a catch-up as a peak, and says what was read', () => {
    const caughtUp = gain({ gained: 300, estimated: 30, since: '2026-02-20' });
    const [point] = trendPoints(series(caughtUp), 'downloads', 'gain', [], labels);
    expect(point).toMatchObject({ value: 30, estimated: true, notes: ['300 since 2026-02-20'] });
  });

  it('says what was read when only the end of a reading falls elsewhere', () => {
    const shared = gain({ gained: 60, estimated: 85.7 });
    const [point] = trendPoints(series(shared), 'downloads', 'gain', [], labels);
    expect(point).toMatchObject({ value: 85.7, notes: ['60 read'] });
    const [sum] = trendPoints(series(shared), 'downloads', 'total', [], labels);
    expect(sum?.notes).toEqual([]);
  });

  it('keeps an unknown gain unknown, with its reason', () => {
    const unknown = gain({ gained: null, unknown: 'notPublished', cumulative: null });
    const [point] = trendPoints(series(unknown), 'downloads', 'gain', [], labels);
    expect(point?.unknown).toBe('notPublished');
    expect(trendPoints(series(unknown), 'downloads', 'gain', [], labels)[0]?.value).toBeNull();
    expect(trendPoints(series(unknown), 'downloads', 'total', [], labels)[0]?.value).toBeNull();
  });

  it('marks the events of the step, releases first', () => {
    const events = [
      event('2026-03-01', 'published'),
      event('2026-03-02', 'updated'),
      event('2026-03-08', 'published', 'b'),
      event('2026-03-09', 'updated'),
    ];
    const [point] = trendPoints(series(gain(), true), 'downloads', 'gain', events, labels);
    expect(point?.marker).toBe('release');
    expect(point?.notes).toEqual(['in progress', 'updated a', 'published b']);
  });

  it('sums up the events that would not fit', () => {
    const events = Array.from({ length: 6 }, () => event('2026-03-03', 'updated'));
    const [point] = trendPoints(series(gain()), 'downloads', 'gain', events, labels);
    expect(point?.marker).toBe('update');
    expect(point?.notes?.at(-1)).toBe('+2');
  });
});
