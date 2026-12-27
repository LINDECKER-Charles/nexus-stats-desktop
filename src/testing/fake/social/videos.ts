import type { ModVideos } from '../../../app/core/ipc/bindings/ModVideos';
import type { SocialOverview } from '../../../app/core/ipc/bindings/SocialOverview';
import type { Video } from '../../../app/core/ipc/bindings/Video';
import type { VideoCounts } from '../../../app/core/ipc/bindings/VideoCounts';
import type { VideoDraft } from '../../../app/core/ipc/bindings/VideoDraft';
import type { VideoPreview } from '../../../app/core/ipc/bindings/VideoPreview';
import type { VideoReading } from '../../../app/core/ipc/bindings/VideoReading';
import type { VideoTotals } from '../../../app/core/ipc/bindings/VideoTotals';
import { thumbnail } from '../artwork';
import { fail } from '../profiles';
import type { FakeWorld } from '../world';
import { accountOf } from './accounts';
import { counterOf, requireCount, totalOf } from './counters';
import { readLink } from './links';
import type { FakeVideo } from './state';

type Counter = keyof VideoCounts;

function figure({ days }: FakeVideo, counter: Counter) {
  return counterOf(
    days.flatMap(({ day, counts }) => {
      const value = counts[counter];
      return value === null ? [] : [{ day, value }];
    }),
  );
}

function videoOf(world: FakeWorld, video: FakeVideo): Video {
  const { id, platform, url, title, thumbnailUrl, publishedOn, accountId, modUids } = video;
  return {
    ...{ id, platform, url, title, thumbnailUrl, publishedOn, accountId },
    mods: [...world.mods, ...world.removedMods]
      .map((mod) => mod.ref)
      .filter((mod) => modUids.includes(mod.uid)),
    figures: {
      views: figure(video, 'views'),
      likes: figure(video, 'likes'),
      comments: figure(video, 'comments'),
    },
  };
}

function totalsOf(videos: readonly Video[]): VideoTotals {
  const total = (counter: Counter) => totalOf(videos.map(({ figures }) => figures[counter]));
  return {
    videos: videos.length,
    views: total('views'),
    likes: total('likes'),
    comments: total('comments'),
  };
}

/** Most recently published first, then those whose day is unknown. */
function byDay(left: FakeVideo, right: FakeVideo): number {
  return (right.publishedOn ?? '').localeCompare(left.publishedOn ?? '') || right.id - left.id;
}

export function overview(world: FakeWorld): SocialOverview {
  const videos = world.social.videos.toSorted(byDay).map((video) => videoOf(world, video));
  return { accounts: world.social.accounts.map(accountOf), videos, totals: totalsOf(videos) };
}

export function videosOfMod(world: FakeWorld, uid: string): ModVideos {
  if (![...world.mods, ...world.removedMods].some(({ ref }) => ref.uid === uid)) {
    throw fail('modNotFound', `mod ${uid} is not tracked`);
  }
  const videos = world.social.videos
    .filter(({ modUids }) => modUids.includes(uid))
    .toSorted(byDay)
    .map((video) => ({ video: videoOf(world, video), days: video.days }));
  return { videos, totals: totalsOf(videos.map(({ video }) => video)) };
}

/** @param online whether Nexus Mods can be asked for a title: it only knows those of YouTube. */
export function preview(world: FakeWorld, link: string, online: boolean): VideoPreview {
  const { platform, url, externalId } = readLink(link, 'video');
  const known = world.social.videos.find((video) => video.url === url);
  if (known) {
    const { title, thumbnailUrl } = known;
    return { platform, url, title, thumbnailUrl, known: videoOf(world, known) };
  }
  const title = platform === 'youtube' && online ? `Lantern workshop ${externalId}` : null;
  return { platform, url, title, thumbnailUrl: title && thumbnail(title, 200), known: null };
}

function find(world: FakeWorld, id: number): FakeVideo {
  const video = world.social.videos.find((candidate) => candidate.id === id);
  if (!video) {
    throw fail('invalidInput', `no video ${id}`);
  }
  return video;
}

function requireValid({ title, publishedOn, counts }: VideoDraft, day: string): void {
  const length = title.trim().length;
  if (length === 0 || length > 200 || (publishedOn ?? '') > day) {
    throw fail('invalidInput', 'wrong title or day');
  }
  requireCounts(counts);
}

function requireCounts(counts: VideoCounts): void {
  Object.values(counts).forEach((count) => {
    requireCount(count ?? 0);
  });
}

/** @param id `null` to add a video. */
export function saveVideo(
  world: FakeWorld,
  id: number | null,
  draft: VideoDraft,
  day: string,
): Video {
  const { platform, url } = readLink(draft.url, 'video');
  requireValid(draft, day);
  const known = world.social.videos.find((video) => video.url === url);
  if (known && known.id !== id) {
    throw fail('alreadyExists', `already recorded: ${url}`);
  }
  if (id !== null && find(world, id).url !== url) {
    throw fail('invalidInput', 'a video cannot become another one');
  }
  const { thumbnailUrl, publishedOn, accountId, modUids } = draft;
  const account = world.social.accounts.find((candidate) => candidate.id === accountId);
  if (accountId !== null && account?.platform !== platform) {
    throw fail('invalidInput', 'the account is on another platform');
  }
  const details = { title: draft.title.trim(), thumbnailUrl, publishedOn, accountId, modUids };
  let video = known;
  if (video) {
    Object.assign(video, details);
  } else {
    video = { id: world.social.nextId++, platform, url, ...details, days: [] };
    world.social.videos.push(video);
  }
  recordCounts(video, draft.counts, day);
  return videoOf(world, video);
}

function recordCounts(video: FakeVideo, counts: VideoCounts, day: string): void {
  if (Object.values(counts).every((count) => count === null)) {
    return;
  }
  const typed = video.days.find((candidate) => candidate.day === day)?.counts;
  const merged: VideoCounts = {
    views: counts.views ?? typed?.views ?? null,
    likes: counts.likes ?? typed?.likes ?? null,
    comments: counts.comments ?? typed?.comments ?? null,
  };
  video.days = [
    ...video.days.filter((candidate) => candidate.day !== day),
    { day, counts: merged },
  ];
}

export function recordStats(
  world: FakeWorld,
  readings: readonly VideoReading[],
  day: string,
): void {
  // Every one is checked before any is recorded.
  const checked = readings.map(({ videoId, counts }) => {
    requireCounts(counts);
    return { video: find(world, videoId), counts };
  });
  for (const { video, counts } of checked) {
    recordCounts(video, counts, day);
  }
}

export function deleteVideo({ social }: FakeWorld, id: number): void {
  social.videos = social.videos.filter((video) => video.id !== id);
}
