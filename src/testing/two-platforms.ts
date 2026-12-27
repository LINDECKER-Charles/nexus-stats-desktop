import type { VideosOverview } from '../app/core/ipc/bindings/VideosOverview';
import type { FakeNexusStatsApi } from './fake-nexus-stats-api';

/**
 * The same answers with one of the videos on another platform. The sample data only has the one
 * that can be connected, but the screens have to be ready for the next one.
 */
export function onTwoPlatforms(api: FakeNexusStatsApi): FakeNexusStatsApi {
  const read = api.videos.bind(api);
  api.videos = async (memberId) => {
    const overview = await read(memberId);
    const [channel] = overview.channels;
    const [totals] = overview.totals;
    const moved = overview.videos.find(({ mods }) => mods[0]?.name.startsWith('Wayfarer'));
    if (!channel || !totals || !moved) {
      return overview;
    }
    return {
      ...overview,
      channels: [channel, { ...channel, platform: 'tiktok' }],
      videos: overview.videos.map((video) =>
        video === moved ? { ...video, platform: 'tiktok' } : video,
      ),
      totals: [totals, { ...totals, platform: 'tiktok', videos: 1 }],
    } satisfies VideosOverview;
  };
  return api;
}
