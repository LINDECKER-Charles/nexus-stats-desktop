import type { DailyVideo } from '../../../core/ipc/bindings/DailyVideo';
import type { Platform } from '../../../core/ipc/bindings/Platform';
import { videoBreakdown } from './video-breakdown';

const day = '2026-03-10';
const mod = (uid: string) => ({
  uid,
  name: uid,
  url: '',
  gameName: 'Game',
  thumbnailUrl: null,
  adultContent: false,
});
function clip(id: number, platform: Platform, views: number | null, mods = ['Castle']): DailyVideo {
  const gained = { views, likes: id, comments: 0 };
  return {
    video: { id, title: 'Clip ' + String(id), platform, url: '', thumbnailUrl: null },
    mods: mods.map(mod),
    publishedOn: '2026-03-01',
    readOn: day,
    totals: { views: 100 * id, likes: 10 * id, comments: 0 },
    gained,
    periods: [
      { days: 1, gained, observed: true, partial: { views: false, likes: false, comments: false } },
    ],
  };
}
describe('videoBreakdown', () => {
  it('counts photos and videos once per platform, even with multiple links', () => {
    const post = clip(1, 'tiktok', 7, ['Castle', 'Castle', 'Loft']);
    const videos = [
      post,
      clip(2, 'tiktok', 10),
      clip(3, 'youtube', 19),
      clip(4, 'youtube', 1),
      clip(5, 'youtube', 5),
    ];
    const { platforms, active } = videoBreakdown(videos, day, 1);
    expect(platforms.map((p) => [p.platform, p.clips.length, p.metrics.views.gain])).toEqual([
      ['tiktok', 2, 17],
      ['youtube', 3, 25],
    ]);
    expect(active.map((g) => g.mod?.name)).toEqual(['Castle', 'Loft']);
    const castle = active[0]?.platforms[0];
    expect(castle?.clips.map((c) => c.video.id)).toEqual([2, 1]);
    expect(castle?.metrics.views).toEqual({
      gain: 17,
      total: 300,
      partial: false,
      totalPartial: false,
    });
    expect(castle?.metrics.likes.gain).toBe(3);
    expect(castle?.metrics.comments.gain).toBe(0);
    expect(active[1]?.platforms[0]?.metrics.views.gain).toBe(7);
  });
  it('ranks by best single platform and re-ranks when filtering', () => {
    const rows = [clip(1, 'tiktok', 8), clip(2, 'youtube', 7), clip(3, 'youtube', 9, ['Loft'])];
    expect(videoBreakdown(rows, day, 1).active.map((x) => x.mod?.name)).toEqual(['Loft', 'Castle']);
    const filtered = videoBreakdown(rows, day, 1, 'tiktok');
    expect(filtered.active.map((x) => x.mod?.name)).toEqual(['Castle']);
    expect(filtered.platforms).toHaveLength(2);
    expect(filtered.active[0]?.platforms[0]?.metrics.views.gain).toBe(8);
  });
  it('identifies stale totals, partial counters and unknowns independently', () => {
    const one = clip(1, 'youtube', null);
    one.readOn = '2026-03-06';
    one.totals.likes = null;
    const two = clip(2, 'youtube', -4);
    two.periods.forEach((p) => (p.partial.comments = true));
    const metrics = videoBreakdown([one, two], day, 1).platforms[0]?.metrics;
    expect(metrics?.views).toEqual({ gain: -4, total: 300, partial: true, totalPartial: true });
    expect(metrics?.likes).toEqual({ gain: 3, total: 20, partial: false, totalPartial: true });
    expect(metrics?.comments).toMatchObject({ gain: 0, partial: true });
    expect(videoBreakdown([one], day, 1).platforms[0]?.metrics.views.gain).toBeNull();
  });
  it('separates quiet and missing readings and preserves cancelling changes', () => {
    const rows = [
      clip(1, 'youtube', 0, []),
      clip(2, 'youtube', null, ['Loft']),
      clip(3, 'tiktok', -1),
      clip(4, 'tiktok', 1),
    ];
    for (const row of rows) row.gained.likes = 0;
    const data = videoBreakdown(rows, day, 1);
    expect(data.active.map((g) => g.mod?.name)).toEqual(['Castle']);
    expect(data.quiet.map((g) => g.mod)).toEqual([null]);
    expect(data.unknown.map((g) => g.mod?.name)).toEqual(['Loft']);
  });
  it('excludes future publications except for explicitly reported activity in platform time', () => {
    const later = clip(1, 'youtube', null);
    later.publishedOn = '2026-03-11';
    later.readOn = '2026-03-11';
    later.gained.likes = later.gained.comments = null;
    expect(videoBreakdown([later], day, 1).platforms).toHaveLength(0);
    later.gained.views = 42;
    expect(videoBreakdown([later], day, 1).platforms[0]?.metrics.views).toMatchObject({
      gain: 42,
      total: null,
    });
  });
});
