import { addDays, toLocalDay } from '../../../app/core/format/local-day';
import type { ModPostsReading } from '../../../app/core/ipc/bindings/ModPostsReading';
import type { PostsDayPoint } from '../../../app/core/ipc/bindings/PostsDayPoint';
import type { PostsSummary } from '../../../app/core/ipc/bindings/PostsSummary';
import type { TypedCounter } from '../../../app/core/ipc/bindings/TypedCounter';
import { fail } from '../profiles';
import type { FakeWorld } from '../world';
import { counterOf, requireCount, totalOf, typeNumber } from './counters';

/** @param day last one taken into account; the latest when omitted. */
export function postsOf(world: FakeWorld, uid: string, day?: string): TypedCounter | null {
  const numbers = world.social.posts.get(uid) ?? [];
  return counterOf(day === undefined ? numbers : numbers.filter((typed) => typed.day <= day));
}

export function postsSummary(world: FakeWorld, day: string): PostsSummary | null {
  const counters = world.mods.map(({ ref }) => postsOf(world, ref.uid, day));
  const total = totalOf(counters);
  if (total.value === null) {
    return null;
  }
  const gains = counters.flatMap((counter) =>
    counter?.day === day && counter.gain ? [counter.gain] : [],
  );
  const since = gains.map((gain) => gain.since).sort()[0];
  const amount = gains.reduce((sum, gain) => sum + gain.amount, 0);
  return { total, gain: since === undefined ? null : { amount, since } };
}

export function postsHistory(
  world: FakeWorld,
  uid: string,
  days: number,
  now: Date,
): PostsDayPoint[] {
  return Array.from({ length: days }, (_, index) => {
    const day = addDays(toLocalDay(now), index + 1 - days);
    const counter = postsOf(world, uid, day);
    return { day, gain: counter?.day === day ? counter.gain : null };
  });
}

export function recordPosts(
  world: FakeWorld,
  readings: readonly ModPostsReading[],
  day: string,
): void {
  const known = [...world.mods, ...world.removedMods].map(({ ref }) => ref.uid);
  for (const { modUid, posts } of readings) {
    requireCount(posts);
    if (!known.includes(modUid)) {
      throw fail('modNotFound', `mod ${modUid} is not tracked`);
    }
  }
  const { posts: typed } = world.social;
  for (const { modUid, posts } of readings) {
    typed.set(modUid, typeNumber(typed.get(modUid) ?? [], { day, value: posts }));
  }
}
