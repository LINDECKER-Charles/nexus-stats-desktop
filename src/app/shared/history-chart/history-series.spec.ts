import {
  accountSeries,
  dailySeries,
  metricsOf,
  monthlySeries,
  type PointLabels,
  postsSeries,
  seriesTotal,
} from './history-series';

const labels: PointLabels = {
  shortDay: (day) => `short ${day}`,
  longDay: (day) => `long ${day}`,
  month: (year, month) => `${year}/${month}`,
};

describe('history series', () => {
  it('keeps days without data apart from days without gain', () => {
    const history = [
      { day: '2026-01-01', downloads: null, endorsements: 2 },
      { day: '2026-01-02', downloads: 0, endorsements: null },
    ];
    expect(dailySeries(history, 'downloads', labels)).toEqual([
      { label: 'short 2026-01-01', title: 'long 2026-01-01', value: null },
      { label: 'short 2026-01-02', title: 'long 2026-01-02', value: 0 },
    ]);
    expect(dailySeries(history, 'endorsements', labels).map((point) => point.value)).toEqual([
      2,
      null,
    ]);
  });

  it('reads the counters of the account, unknown on a day without a reading', () => {
    const history = [
      { day: '2026-01-01', gains: null },
      { day: '2026-01-02', gains: { kudos: 0, profileViews: 31, since: null } },
    ];
    expect(accountSeries(history, 'profileViews', labels)).toEqual([
      { label: 'short 2026-01-01', title: 'long 2026-01-01', value: null },
      { label: 'short 2026-01-02', title: 'long 2026-01-02', value: 31 },
    ]);
    expect(accountSeries(history, 'kudos', labels).map((point) => point.value)).toEqual([null, 0]);
  });

  it('only offers the counters of the account per day, for a whole account', () => {
    expect(metricsOf('days', { account: true })).toEqual([
      'downloads',
      'endorsements',
      'kudos',
      'profileViews',
    ]);
    expect(metricsOf('days', {})).toEqual(['downloads', 'endorsements']);
    expect(metricsOf('days', { posts: true })).toEqual(['downloads', 'endorsements', 'posts']);
    expect(metricsOf('months', { account: true })).toEqual(metricsOf('months', {}));
  });

  it('says how far a gain of posts goes back, unless it is to the day before', () => {
    const history = [
      { day: '2026-01-05', gain: { amount: -2, since: '2026-01-01' } },
      { day: '2026-01-06', gain: { amount: 3, since: '2026-01-05' } },
      { day: '2026-01-07', gain: null },
    ];
    const ofPosts = {
      ...labels,
      countedSince: (day: string) => `since ${day}`,
      notTyped: () => 'none',
    };
    expect(postsSeries(history, ofPosts)).toMatchObject([
      { value: -2, notes: ['since 2026-01-01'] },
      { value: 3 },
      { value: null, unknown: 'none' },
    ]);
    expect(postsSeries(history, ofPosts)[1]?.notes).toBeUndefined();
  });

  it('reads the requested monthly metric', () => {
    const months = [{ year: 2026, month: 3, downloads: 50, uniqueDownloads: 20 }];
    expect(monthlySeries(months, 'downloads', labels)[0]).toEqual({
      label: '2026/3',
      title: '2026/3',
      value: 50,
    });
    expect(monthlySeries(months, 'uniqueDownloads', labels)[0]?.value).toBe(20);
  });

  it('totals what was observed, or nothing at all', () => {
    const point = (value: number | null) => ({ label: '', title: '', value });
    expect(seriesTotal([point(4), point(null), point(-1)])).toBe(3);
    expect(seriesTotal([point(0)])).toBe(0);
    expect(seriesTotal([point(null)])).toBeNull();
  });
});
