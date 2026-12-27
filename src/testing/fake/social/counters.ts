// Latest values, gains and totals of the numbers read on the platforms or typed by the user.

import type { CounterReading } from '../../../app/core/ipc/bindings/CounterReading';
import type { CounterTotal } from '../../../app/core/ipc/bindings/CounterTotal';
import type { TypedCounter } from '../../../app/core/ipc/bindings/TypedCounter';
import { fail } from '../profiles';

export interface DayValue {
  readonly day: string;
  readonly value: number;
}

/** @param values oldest first, one per day. */
export function readingOf(values: readonly DayValue[]): CounterReading | null {
  const latest = values.at(-1);
  return latest ? { ...latest, previous: values.at(-2) ?? null } : null;
}

/** @param numbers oldest first, one per day. */
export function counterOf(numbers: readonly DayValue[]): TypedCounter | null {
  const latest = readingOf(numbers);
  if (!latest) {
    return null;
  }
  const { day, value, previous } = latest;
  const gain = previous && { amount: value - previous.value, since: previous.day };
  return { day, value, gain };
}

export function totalOf(counters: readonly ({ readonly value: number } | null)[]): CounterTotal {
  const known = counters.filter((counter) => counter !== null);
  return {
    value: known.length === 0 ? null : known.reduce((total, { value }) => total + value, 0),
    unknown: counters.length - known.length,
  };
}

/** Given again on the same day, a number replaces the first one. */
export function setNumber(numbers: readonly DayValue[], given: DayValue): DayValue[] {
  return [...numbers.filter(({ day }) => day !== given.day), given];
}

export function requireCount(value: number): void {
  if (!Number.isSafeInteger(value) || value < 0) {
    throw fail('invalidInput', `not a counter: ${value}`);
  }
}
