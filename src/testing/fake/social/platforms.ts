import type { AccessGrant } from '../../../app/core/ipc/bindings/AccessGrant';
import type { AccessKind } from '../../../app/core/ipc/bindings/AccessKind';
import type { Channel } from '../../../app/core/ipc/bindings/Channel';
import type { IpcError } from '../../../app/core/ipc/bindings/IpcError';
import type { Platform } from '../../../app/core/ipc/bindings/Platform';
import { fail } from '../profiles';
import type { FakeWorld } from '../world';
import { readingOf, setNumber } from './counters';
import { sampleChannel, sampleLibrary } from './samples';
import { CHANNELS } from './seeds';
import type { FakeChannel } from './state';
import { recordDay } from './videos';

/** Those that can be connected. */
export const KINDS: Partial<Record<Platform, AccessKind>> = {
  youtube: 'consent',
  tiktok: 'consent',
};

/** Checks what can be before asking anything to the platform. */
export function requireGrant(platform: Platform, grant: AccessGrant, clientKnown: boolean): void {
  const kind = KINDS[platform];
  if (!kind || (kind === 'token') !== (grant.type === 'token')) {
    throw fail('invalidInput', `${platform} is not connected that way`);
  }
  if (grant.type === 'knownClient' && !clientKnown) {
    throw fail('invalidInput', `no client is known for ${platform}`);
  }
}

function channelOf({ followers, ...channel }: FakeChannel): Channel {
  return { ...channel, followers: readingOf(followers) };
}

/** What the first reading of a channel finds. */
function listVideos({ mods, removedMods, social }: FakeWorld, platform: Platform, now: Date): void {
  const firstIndex = Math.max(0, ...social.videos.map(({ id }) => id));
  social.videos.push(...sampleLibrary(platform, [...mods, ...removedMods], firstIndex, now));
}

/** An access given again brings back the same channel, and what was read there stays. */
export function connect(world: FakeWorld, platform: Platform, now: Date): Channel {
  const { social } = world;
  const lost = social.channels.find((channel) => channel.platform === platform);
  if (lost) {
    Object.assign(lost, { lastError: null, erasedOn: null, lastReadAt: now.toISOString() });
    return channelOf(lost);
  }
  const channel = sampleChannel(CHANNELS[platform], now);
  social.channels.push(channel);
  listVideos(world, platform, now);
  return channelOf(channel);
}

export function disconnect({ social }: FakeWorld, platform: Platform): void {
  if (!social.channels.some((channel) => channel.platform === platform)) {
    throw fail('notConnected', `${platform} is not connected`);
  }
  social.channels = social.channels.filter((channel) => channel.platform !== platform);
  social.videos = social.videos.filter((video) => video.platform !== platform);
}

/**
 * Asks every channel for its figures.
 *
 * @param failure what every platform answers instead, if anything.
 * @returns the first failure, once all of them were tried.
 */
export function readAll(
  world: FakeWorld,
  failure: IpcError | null,
  now: Date,
  day: string,
): IpcError | null {
  const { social } = world;
  for (const channel of social.channels) {
    // An access that was withdrawn only comes back with a new one.
    channel.lastError = channel.erasedOn === null ? failure : channel.lastError;
    if (channel.lastError) {
      continue;
    }
    if (channel.lastReadAt === null) {
      listVideos(world, channel.platform, now);
    }
    channel.lastReadAt = now.toISOString();
    const followers = channel.followers.at(-1);
    if (followers) {
      channel.followers = setNumber(channel.followers, { day, value: followers.value + 1 });
    }
    for (const video of social.videos.filter(({ platform }) => platform === channel.platform)) {
      const { views, likes, comments } = video.counts;
      video.counts = {
        views: views && views + 3 + (video.id % 7),
        likes: likes && likes + 1,
        comments,
      };
      if (video.followed) {
        recordDay(video, day);
      }
    }
  }
  return social.channels.find(({ lastError }) => lastError !== null)?.lastError ?? null;
}
