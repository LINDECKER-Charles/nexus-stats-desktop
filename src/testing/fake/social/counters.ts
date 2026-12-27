// Gains and totals of the numbers typed by the user.

import type { TypedCounter } from '../../../app/core/ipc/bindings/TypedCounter';
import type { TypedTotal } from '../../../app/core/ipc/bindings/TypedTotal';
import { fail } from '../profiles';

export interface TypedNumber {
  readonly day: string;
  readonly value: number;
}

/** @param numbers oldest first, one per day. */
export function counterOf(numbers: readonly TypedNumber[]): TypedCounter | null {
  const latest = numbers.at(-1);
  if (!latest) {
    return null;
  }
  const previous = numbers.at(-2);
  return {
    ...latest,
    gain: previous ? { amount: latest.value - previous.value, since: previous.day } : null,
  };
}

export function totalOf(counters: readonly (TypedCounter | null)[]): TypedTotal {
  const known = counters.filter((counter) => counter !== null);
  return {
    value: known.length === 0 ? null : known.reduce((total, { value }) => total + value, 0),
    unknown: counters.length - known.length,
  };
}

/** Typed again on the same day, a number replaces the first one. */
export function typeNumber(numbers: readonly TypedNumber[], typed: TypedNumber): TypedNumber[] {
  return [...numbers.filter(({ day }) => day !== typed.day), typed];
}

export function requireCount(value: number): void {
  if (!Number.isSafeInteger(value) || value < 0) {
    throw fail('invalidInput', `not a counter: ${value}`);
  }
}
