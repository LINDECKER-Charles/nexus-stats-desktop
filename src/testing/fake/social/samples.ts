import { addDays, toLocalDay } from '../../../app/core/format/local-day';
import type { VideoCounts } from '../../../app/core/ipc/bindings/VideoCounts';
import type { VideoDay } from '../../../app/core/ipc/bindings/VideoDay';
import { thumbnail } from '../artwork';
import { fail } from '../profiles';
import { between, seededRandom } from '../random';
import type { Scenario } from '../scenario';
import type { FakeMod } from '../world';
import { unfollowedVideos } from './library';
import { type ChannelSeed, SEEDS, type VideoSeed } from './seeds';
import { emptySocial, type FakeChannel, type FakeVideo, type SocialState } from './state';

/** Day on which the application was closed. */
const UNREAD = 5;
/** YouTube gives the gains of a day two or three days later. */
const LATE = 3;
const ERASED_IN = 18;

type Counter = keyof VideoCounts;

const countsOf = ([views, likes, comments]: VideoSeed['counts']): VideoCounts => ({
  views,
  likes,
  comments,
});

function each(counts: VideoCounts, change: (value: number, counter: Counter) => number) {
  const of = (counter: Counter) => {
    const value = counts[counter];
    return value === null ? null : Math.max(0, change(value, counter));
  };
  return { views: of('views'), likes: of('likes'), comments: of('comments') };
}

/** Walks back from today, taking away what each day brought. */
function history(seed: VideoSeed, index: number, now: Date): VideoDay[] {
  const { days: length = 0, likesTakenBack = 0 } = seed.follow ?? {};
  const random = seededRandom(400 + index);
  const days: VideoDay[] = [];
  let totals = countsOf(seed.counts);
  for (let ago = 0; ago < length; ago++) {
    const gained = each(totals, (value) =>
      ago === length - 1 ? 0 : between(random, 0, Math.ceil((value * 2) / (seed.age + 10))),
    );
    const known = seed.platform === 'youtube' && ago >= LATE;
    if (ago !== UNREAD || known) {
      days.unshift({
        day: addDays(toLocalDay(now), -ago),
        totals: ago === UNREAD ? { views: null, likes: null, comments: null } : totals,
        gained: known ? gained : null,
      });
    }
    const back = ago === 0 ? likesTakenBack : 0;
    totals = each(totals, (value, counter) =>
      counter === 'likes' && back > 0 ? value + back : value - (gained[counter] ?? 0),
    );
  }
  return days;
}

function link(id: number): string {
  return `https://www.youtube.com/watch?v=Lantern_${String(id).padStart(3, '0')}`;
}

function sampleVideo(seed: VideoSeed, index: number, mods: readonly FakeMod[], now: Date) {
  const id = index + 1;
  const publishedAt = new Date(now);
  publishedAt.setDate(publishedAt.getDate() - seed.age);
  const links = (seed.described ?? []).flatMap((position) => mods[position]?.ref.url ?? []);
  const video: FakeVideo = {
    ...{ id, platform: seed.platform, url: link(id), title: seed.title },
    description: ['Made in the workshop.', ...links].join('\n'),
    thumbnailUrl: seed.picture === false ? null : thumbnail(seed.title, (index * 83) % 360),
    visibility: seed.visibility ?? 'public',
    publishedAt: publishedAt.toISOString(),
    counts: countsOf(seed.counts),
    followed: seed.follow !== undefined,
    modUids: seed.follow?.mods.flatMap((position) => mods[position]?.ref.uid ?? []) ?? [],
    days: history(seed, index, now),
  };
  return video;
}

export function sampleChannel(seed: ChannelSeed, now: Date): FakeChannel {
  const { platform, name, url } = seed;
  const followers = seed.followers.map(([ago, value]) => ({
    day: addDays(toLocalDay(now), -ago),
    value,
  }));
  const state = { lastReadAt: now.toISOString(), lastError: null, erasedOn: null };
  return { platform, name, url, followers, ...state };
}

/** What a channel that was just connected holds: nothing is followed yet. */
export function sampleLibrary(
  platform: VideoSeed['platform'],
  mods: readonly FakeMod[],
  firstIndex: number,
  now: Date,
): FakeVideo[] {
  return unfollowedVideos(platform, mods).map((seed, index) =>
    sampleVideo(seed, firstIndex + index, mods, now),
  );
}

function loseAccess(channel: FakeChannel, now: Date): void {
  const lastRead = new Date(now);
  lastRead.setDate(lastRead.getDate() - (30 - ERASED_IN));
  channel.lastReadAt = lastRead.toISOString();
  channel.lastError = fail('platformRefused', 'the access was withdrawn');
  channel.erasedOn = addDays(toLocalDay(now), ERASED_IN);
}

export function sampleSocial(scenario: Scenario, mods: readonly FakeMod[], now: Date): SocialState {
  const seed = SEEDS[scenario];
  if (!seed) {
    return emptySocial();
  }
  const channels = seed.channels.map((channel) => sampleChannel(channel, now));
  const [first] = channels;
  if (scenario === 'access-lost' && first) {
    loseAccess(first, now);
  }
  const isUnread = scenario === 'first-reading-failed';
  if (isUnread && first) {
    Object.assign(first, {
      followers: [],
      lastReadAt: null,
      lastError: fail('network', 'timed out'),
    });
  }
  const listed = isUnread ? [] : seed.channels;
  const seeds = [
    ...seed.videos,
    ...listed.flatMap(({ platform }) => unfollowedVideos(platform, mods)),
  ];
  const posts = Object.entries(seed.posts).map(([position, numbers]) => {
    const typed = numbers.map(([ago, value]) => ({ day: addDays(toLocalDay(now), -ago), value }));
    return [mods[Number(position)]?.ref.uid ?? '', typed] as const;
  });
  return {
    channels,
    videos: seeds.map((video, index) => sampleVideo(video, index, mods, now)),
    posts: new Map(posts),
  };
}
