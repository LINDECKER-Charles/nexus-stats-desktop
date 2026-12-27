import type { ModRef } from '../../../app/core/ipc/bindings/ModRef';
import type { ModVideos } from '../../../app/core/ipc/bindings/ModVideos';
import type { PlatformTotals } from '../../../app/core/ipc/bindings/PlatformTotals';
import type { Video } from '../../../app/core/ipc/bindings/Video';
import type { VideoCounter } from '../../../app/core/ipc/bindings/VideoCounter';
import type { VideoHistory } from '../../../app/core/ipc/bindings/VideoHistory';
import type { VideoLink } from '../../../app/core/ipc/bindings/VideoLink';
import type { VideoRef } from '../../../app/core/ipc/bindings/VideoRef';
import type { VideosOverview } from '../../../app/core/ipc/bindings/VideosOverview';
import { fail } from '../profiles';
import type { FakeWorld } from '../world';
import { readingOf, totalOf } from './counters';
import type { FakeVideo } from './state';

function figure({ days }: FakeVideo, counter: VideoCounter) {
  return readingOf(
    days.flatMap(({ day, totals }) => {
      const value = totals[counter];
      return value === null ? [] : [{ day, value }];
    }),
  );
}

/** Without case nor accents. */
const plain = (text: string) =>
  text
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .toLowerCase();

/** `/mods/10` is not in `/mods/104`. */
function holdsAddress(description: string, { url }: ModRef): boolean {
  const start = description.indexOf(url);
  return start >= 0 && !/^\d/.test(description.slice(start + url.length));
}

function suggestions({ mods }: FakeWorld, { title, description, modUids }: FakeVideo): ModRef[] {
  if (modUids.length > 0) {
    return [];
  }
  const tracked = mods.map(({ ref }) => ref);
  const addressed = tracked.filter((mod) => holdsAddress(description, mod));
  return addressed.length > 0
    ? addressed
    : tracked.filter(({ name }) => plain(title).includes(plain(name)));
}

const known = (world: FakeWorld) => [...world.mods, ...world.removedMods].map(({ ref }) => ref);

export function refOf({ id, platform, url, title, thumbnailUrl }: FakeVideo): VideoRef {
  return { id, platform, url, title, thumbnailUrl };
}

function videoOf(world: FakeWorld, video: FakeVideo): Video {
  const { visibility, publishedAt, followed, modUids } = video;
  return {
    ...refOf(video),
    ...{ visibility, publishedAt, followed },
    mods: known(world).filter(({ uid }) => modUids.includes(uid)),
    suggestedMods: suggestions(world, video),
    figures: {
      views: figure(video, 'views'),
      likes: figure(video, 'likes'),
      comments: figure(video, 'comments'),
    },
  };
}

function totalsOf(world: FakeWorld, videos: readonly Video[]): PlatformTotals[] {
  return world.social.channels.flatMap(({ platform }) => {
    const own = videos.filter((video) => video.platform === platform);
    const total = (counter: VideoCounter) => totalOf(own.map(({ figures }) => figures[counter]));
    const [views, likes, comments] = [total('views'), total('likes'), total('comments')];
    return own.length === 0 ? [] : [{ platform, videos: own.length, views, likes, comments }];
  });
}

export function library(world: FakeWorld): Video[] {
  return world.social.videos
    .toSorted((left, right) => right.publishedAt.localeCompare(left.publishedAt))
    .map((video) => videoOf(world, video));
}

export function overview(world: FakeWorld): VideosOverview {
  const all = library(world);
  const videos = all.filter(({ followed }) => followed);
  return {
    channels: world.social.channels.map(({ followers, ...channel }) => ({
      ...channel,
      followers: readingOf(followers),
    })),
    videos,
    totals: totalsOf(world, videos),
    notFollowed: all.length - videos.length,
  };
}

function requireMod(world: FakeWorld, uid: string): void {
  if (!known(world).some((mod) => mod.uid === uid)) {
    throw fail('modNotFound', `mod ${uid} is not tracked`);
  }
}

export function videosOfMod(world: FakeWorld, uid: string): ModVideos {
  requireMod(world, uid);
  const videos = library(world).filter(({ mods }) => mods.some((mod) => mod.uid === uid));
  return { videos, totals: totalsOf(world, videos) };
}

function find(world: FakeWorld, id: number): FakeVideo {
  const video = world.social.videos.find((candidate) => candidate.id === id);
  if (!video) {
    throw fail('invalidInput', `no video ${id}`);
  }
  return video;
}

export function history(world: FakeWorld, id: number): VideoHistory {
  const video = find(world, id);
  if (!video.followed) {
    throw fail('invalidInput', `video ${id} is not followed`);
  }
  return { video: videoOf(world, video), days: video.days };
}

/** Keeps what the platform says today. */
export function recordDay(video: FakeVideo, day: string): void {
  const former = video.days.find((candidate) => candidate.day === day);
  video.days = [
    ...video.days.filter((candidate) => candidate !== former),
    { day, totals: { ...video.counts }, gained: former?.gained ?? null },
  ];
}

/** @param day `null` when the reading that comes next fails. */
export function follow(world: FakeWorld, links: readonly VideoLink[], day: string | null): void {
  // Every link is checked before any is applied.
  const checked = links.map(({ videoId, modUids }) => {
    modUids.forEach((uid) => {
      requireMod(world, uid);
    });
    return { video: find(world, videoId), modUids };
  });
  for (const { video, modUids } of checked) {
    video.modUids = [...modUids];
    if (!video.followed) {
      video.followed = true;
      if (day !== null) {
        recordDay(video, day);
      }
    }
  }
}

export function unfollow(world: FakeWorld, videoIds: readonly number[]): void {
  for (const video of videoIds.map((id) => find(world, id))) {
    Object.assign(video, { followed: false, modUids: [], days: [] });
  }
}
