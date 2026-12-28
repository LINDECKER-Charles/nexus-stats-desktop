import type { Platform } from '../../../app/core/ipc/bindings/Platform';
import type { FakeMod } from '../world';
import type { VideoSeed } from './seeds';

const EPISODES: readonly ((mod: string) => string)[] = [
  (mod) => `${mod}: the first ten minutes`,
  (mod) => `How I made ${mod.toUpperCase()}`,
  () => 'Installing it from start to finish',
];

/** About no mod in particular: nothing can be suggested. */
const OTHERS = [
  'Workshop diary, week by week',
  'Five tools I could not work without',
  'Your screenshots, volume three',
  'Live: painting textures until midnight',
  'A year of modding in four minutes',
  'Thank you for one thousand subscribers',
] as const;

/** Videos of a channel that nobody follows yet: a few dozens. */
export function unfollowedVideos(platform: Platform, mods: readonly FakeMod[]): VideoSeed[] {
  const about = mods.flatMap(({ ref }, position) =>
    EPISODES.map((title, episode) => ({
      title: title(ref.name),
      // The last one only names its mod in its description.
      described: episode === EPISODES.length - 1 ? [position] : [],
    })),
  );
  const all = [...about, ...OTHERS.map((title) => ({ title, described: [] }))];
  return all.map((video, index) => ({
    ...video,
    platform,
    age: 6 + index * 9,
    counts: [400 + index * 137, 30 + index * 11, index],
    // Only YouTube gives lasting pictures, and lists more than the public videos. Private ones are
    // never read.
    ...(index % 9 === 8 || platform !== 'youtube' ? { picture: false } : {}),
    ...(index % 11 === 10 && platform === 'youtube' ? { visibility: 'unlisted' as const } : {}),
  }));
}
