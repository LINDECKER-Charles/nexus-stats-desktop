import type { Endorsement } from '../../app/core/ipc/bindings/Endorsement';
import type { ModSeed } from './catalog';
import { endorsersOf, newEndorser } from './members';
import { between, pick } from './random';

/** Days covered by the endorsement history loaded by the first synchronisation. */
export const ENDORSEMENT_DAYS = 30;
/** Days whose endorsements were read so far: older ones are "still being read". */
export const COMPLETED_DAYS = 200;

const latestFirst = (left: Endorsement, right: Endorsement) =>
  right.endorsedAt.localeCompare(left.endorsedAt);

export function recentEndorsements(random: () => number, seed: ModSeed, now: Date): Endorsement[] {
  const result: Endorsement[] = [];
  const known = new Set<number>();
  const midnight = midnightOf(now, 0);
  const elapsedToday = now.getTime() - midnight.getTime();
  for (let ago = 0; ago < Math.min(ENDORSEMENT_DAYS, seed.age); ago++) {
    const count = random() < seed.appeal ? between(random, 1, seed.pace > 100 ? 4 : 2) : 0;
    for (let index = 0; index < count; index++) {
      const at = midnightOf(now, ago);
      // Today's endorsements must not be in the future.
      at.setTime(at.getTime() + random() * (ago === 0 ? elapsedToday : 86_000_000));
      if (ago > (seed.oddities?.removed ?? -1)) {
        result.push({ ...newEndorser(random, known), endorsedAt: at.toISOString() });
      }
    }
  }
  return result.sort(latestFirst);
}

export function olderEndorsements(
  random: () => number,
  seed: ModSeed,
  recent: readonly Endorsement[],
  now: Date,
): Endorsement[] {
  const known = endorsersOf(recent);
  const result: Endorsement[] = [];
  for (let ago = ENDORSEMENT_DAYS; ago < Math.min(COMPLETED_DAYS, seed.age); ago++) {
    if (random() < seed.appeal) {
      const at = midnightOf(now, ago);
      // Mostly in the evening.
      const hour = pick(random, [8, 12, 13, 17, 18, 19, 20, 20, 21, 21, 22, 23]);
      at.setHours(hour, between(random, 0, 59));
      result.push({ ...newEndorser(random, known), endorsedAt: at.toISOString() });
    }
  }
  return result.sort(latestFirst);
}

/** Those given before the ones above. */
export function unknownEndorsements(seed: ModSeed): number {
  return seed.age > COMPLETED_DAYS ? Math.round(seed.downloads * 0.008) : 0;
}

function midnightOf(now: Date, ago: number): Date {
  return new Date(now.getFullYear(), now.getMonth(), now.getDate() - ago);
}
