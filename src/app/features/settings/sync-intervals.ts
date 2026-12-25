import type { PluralKey } from '../../core/i18n/translation-key';

const INTERVALS: readonly number[] = [15, 30, 60, 120, 240, 720];

export interface Duration {
  readonly unit: Extract<PluralKey, 'units.minutes' | 'units.hours'>;
  readonly count: number;
}

/** Choices in minutes, with the current one even when it is not a usual value. */
export function syncIntervals(current: number): number[] {
  return [...new Set([...INTERVALS, current])].sort((left, right) => left - right);
}

export function durationOf(minutes: number): Duration {
  return minutes % 60 === 0
    ? { unit: 'units.hours', count: minutes / 60 }
    : { unit: 'units.minutes', count: minutes };
}
