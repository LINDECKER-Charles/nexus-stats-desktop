import type { ModSeed } from './catalog';
import { between } from './random';

/** Days ago on which the application was not running. */
export const UNOBSERVED_DAYS: readonly number[] = [9, 10, 23, 47, 131];
/** The same, with a gap that a period of seven days cuts in two. */
export const UNOBSERVED_LATELY: readonly number[] = [6, 7, 8, 23, 47];

const RECENT_DAYS = 90;

/** By days ago, from today back to the release. Adds up to the downloads of the mod. */
export function dailyGains(random: () => number, older: () => number, seed: ModSeed): number[] {
  const { age, pace, downloads, oddities = {} } = seed;
  const gains = Array.from({ length: age + 1 }, () => 0);
  // Oldest first.
  for (let ago = RECENT_DAYS - 1; ago >= 0; ago--) {
    const gain = between(random, Math.round(pace * 0.4), Math.round(pace * 1.6));
    if (ago <= age && ago > (oddities.removed ?? -1)) {
      gains[ago] = ago === oddities.corrected ? -Math.round(pace * 0.8) : gain;
    }
  }
  const left = downloads - sum(gains);
  // Mods are downloaded the most when they come out.
  const weights = gains.map((_, ago) =>
    ago < RECENT_DAYS ? 0 : (0.5 + older()) * (1 + 3 * Math.exp((ago - age) / 20)),
  );
  const whole = sum(weights);
  weights.forEach((weight, ago) => {
    if (weight > 0) {
      gains[ago] = Math.floor((left * weight) / whole);
    }
  });
  gains[age] = (gains[age] ?? 0) + downloads - sum(gains);
  return gains;
}

/** What is read of these gains: a day without a reading adds its own to the next one. */
export function observedGains(
  gains: readonly number[],
  { age, oddities = {} }: ModSeed,
  observedDays: number,
  unobserved: readonly number[],
): (number | null)[] {
  const { hidden, removed = -1, discovered = observedDays - 1 } = oddities;
  const result: (number | null)[] = Array.from({ length: observedDays }, () => null);
  let carried = 0;
  for (let ago = Math.min(age, discovered); ago > removed; ago--) {
    const isHidden = hidden !== undefined && ago <= hidden.from && ago >= hidden.to;
    // The first reading of a mod that was already there has nothing to be compared with.
    carried += ago === discovered ? 0 : (gains[ago] ?? 0);
    if (ago === discovered || !(isHidden || unobserved.includes(ago))) {
      result[ago] = carried;
      carried = 0;
    }
  }
  return result;
}

function sum(values: readonly number[]): number {
  return values.reduce((total, value) => total + value, 0);
}
