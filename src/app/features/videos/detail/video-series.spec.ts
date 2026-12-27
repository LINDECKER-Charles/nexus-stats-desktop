import type { VideoDay } from '../../../core/ipc/bindings/VideoDay';
import { type SeriesLabels, videoSeries } from './video-series';

const labels: SeriesLabels = {
  shortDay: (day) => day,
  longDay: (day) => `long ${day}`,
  unknown: (kind) => `no ${kind}`,
};
const counts = (views: number | null) => ({ views, likes: null, comments: null });
const read = (day: string, total: number | null, gained: number | null = null): VideoDay => ({
  day,
  totals: counts(total),
  gained: gained === null ? null : counts(gained),
});

describe('series of a video', () => {
  it('shows the gains of the platform, and the days it is still late for', () => {
    const days = [read('2026-03-01', 10, 4), read('2026-03-02', 12, 0), read('2026-03-03', 19)];
    expect(videoSeries(days, 'views', labels)).toEqual({
      kind: 'gained',
      points: [
        { label: '2026-03-01', title: 'long 2026-03-01', value: 4 },
        { label: '2026-03-02', title: 'long 2026-03-02', value: 0 },
        { label: '2026-03-03', title: 'long 2026-03-03', value: null, unknown: 'no gained' },
      ],
    });
  });

  it('shows the values as they are without gains, a day without a reading being unknown', () => {
    const { kind, points } = videoSeries(
      [read('2026-02-27', 10), read('2026-03-02', 8)],
      'views',
      labels,
    );
    expect(kind).toBe('total');
    expect(points.map(({ value }) => value)).toEqual([10, null, null, 8]);
  });

  it('has nothing to show for a counter that was never given', () => {
    expect(videoSeries([read('2026-03-01', 10)], 'likes', labels).points).toEqual([]);
    expect(videoSeries([], 'views', labels).points).toEqual([]);
  });

  it('keeps the last days only', () => {
    const { points } = videoSeries([read('2025-01-01', 1), read('2026-03-01', 2)], 'views', labels);
    expect(points).toHaveLength(90);
    expect(points.at(-1)?.label).toBe('2026-03-01');
  });
});
