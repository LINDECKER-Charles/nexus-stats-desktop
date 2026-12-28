// What the followed videos of each platform did on a day, as the core sums them up.

import { addDays } from '../../../app/core/format/local-day';
import type { CounterOfDay } from '../../../app/core/ipc/bindings/CounterOfDay';
import type { PlatformDay } from '../../../app/core/ipc/bindings/PlatformDay';
import type { VideoCounter } from '../../../app/core/ipc/bindings/VideoCounter';
import type { VideoDay } from '../../../app/core/ipc/bindings/VideoDay';
import type { FakeWorld } from '../world';
import { readingOf, totalOf } from './counters';
import { refOf } from './videos';
import type { FakeVideo } from './state';

const read = ({ totals }: VideoDay) => Object.values(totals).some((value) => value !== null);

/** Latest reading of a video up to that day. */
function latest(video: FakeVideo, until: string): VideoDay | undefined {
  return video.days.filter((day) => day.day <= until && read(day)).at(-1);
}

function lastRead(videos: readonly FakeVideo[], until: string): string | null {
  const days = videos.flatMap((video) => latest(video, until)?.day ?? []);
  return days.length === 0 ? null : days.reduce((last, day) => (day > last ? day : last));
}

function counterOf(videos: readonly FakeVideo[], day: string, counter: VideoCounter): CounterOfDay {
  const totalUntil = (until: string) =>
    totalOf(
      videos.map((video) => {
        const value = latest(video, until)?.totals[counter] ?? null;
        return value === null ? null : { value };
      }),
    );
  const previous = totalUntil(addDays(day, -1));
  const gains = videos.flatMap(
    (video) => video.days.find((it) => it.day === day)?.gained?.[counter] ?? [],
  );
  return {
    total: totalUntil(day),
    previous: previous.value === null ? null : previous,
    gained: gains.length === 0 ? null : gains.reduce((sum, gain) => sum + gain, 0),
  };
}

export function platformDays(world: FakeWorld, day: string): PlatformDay[] {
  return world.social.channels.map(({ platform, followers }) => {
    const videos = world.social.videos.filter((it) => it.platform === platform && it.followed);
    return {
      platform,
      videos: videos.length,
      readOn: lastRead(videos, day),
      previousOn: lastRead(videos, addDays(day, -1)),
      views: counterOf(videos, day, 'views'),
      likes: counterOf(videos, day, 'likes'),
      comments: counterOf(videos, day, 'comments'),
      followers: readingOf(followers.filter((it) => it.day <= day)),
    };
  });
}

export function videosOn(world: FakeWorld, day: string) {
  const mods = [...world.mods, ...world.removedMods].map(({ ref }) => ref);
  const empty = { views: null, likes: null, comments: null };
  return world.social.videos
    .filter((item) => item.followed)
    .map((item) => {
      const reading = latest(item, day);
      return {
        video: refOf(item),
        mods: mods.filter(({ uid }) => item.modUids.includes(uid)),
        readOn: reading?.day ?? null,
        totals: reading?.totals ?? empty,
        gained: item.days.find((entry) => entry.day === day)?.gained ?? empty,
      };
    });
}
