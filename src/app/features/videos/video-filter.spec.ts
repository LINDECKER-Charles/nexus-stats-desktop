import { fakeApi, FIRST_PROFILE } from '../../../testing/provide-fake-api';
import { onTwoPlatforms } from '../../../testing/two-platforms';
import { filterVideos, listed, modsOf, platformOptions, platformsOf } from './video-filter';

describe('video filter', () => {
  it('filters by mod and by platform', async () => {
    const { videos } = await onTwoPlatforms(fakeApi()).videos(FIRST_PROFILE);
    expect(platformsOf(videos)).toEqual(['youtube', 'tiktok']);
    const names = modsOf(videos).map((mod) => mod.name);
    expect(names).toEqual([...new Set(names)].sort());
    const ember = modsOf(videos).find((mod) => mod.name.startsWith('Ember'))?.uid ?? '';
    expect(filterVideos(videos, ember, null)).toHaveLength(2);
    expect(filterVideos(videos, ember, 'tiktok')).toHaveLength(0);
    expect(filterVideos(videos, null, null)).toEqual(videos);
  });

  it('goes back to everything once what was wanted is gone', async () => {
    const { videos } = await onTwoPlatforms(fakeApi()).videos(FIRST_PROFILE);
    const own = videos.filter(({ platform }) => platform === 'youtube');
    expect(listed(platformOptions(videos, 'All'), 'tiktok')).toBe('tiktok');
    expect(listed(platformOptions(own, 'All'), 'tiktok')).toBeNull();
  });
});
