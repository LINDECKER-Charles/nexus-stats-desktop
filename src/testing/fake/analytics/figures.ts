// Same rules as the core, on arrays: see `crates/core/src/queries/analytics`.

import type { Figure } from '../../../app/core/ipc/bindings/Figure';
import type { PointGain } from '../../../app/core/ipc/bindings/PointGain';
import type { UnknownReason } from '../../../app/core/ipc/bindings/UnknownReason';
import { type Counter, dayAt, type Life, type Reading } from './history';

/** Days ago, both ends included. */
export interface Span {
  readonly oldest: number;
  readonly newest: number;
}

export type Known = number | UnknownReason;

/** The part that is over and the one before, or why they are not compared. */
export type Compared = { readonly current: Span; readonly previous: Span } | UnknownReason;

const NEGLIGIBLE = 0.01;

const NOTHING: Figure = {
  value: null,
  unknown: null,
  compared: null,
  previous: null,
  change: null,
  changeRatio: null,
  incomparable: null,
};

export function figure(
  value: Known,
  sides: readonly [number, number] | UnknownReason,
  base: number,
) {
  if (typeof value === 'string') {
    return { ...NOTHING, unknown: value };
  }
  if (typeof sides === 'string') {
    return { ...NOTHING, value, incomparable: sides };
  }
  const [compared, previous] = sides;
  const change = compared - previous;
  const changeRatio = base >= 20 && previous > 0 ? change / previous : null;
  return { ...NOTHING, value, compared, previous, change, changeRatio };
}

export function lengthOf({ oldest, newest }: Span): number {
  return oldest - newest + 1;
}

export function overlap(left: Span, right: Span): Span | null {
  const oldest = Math.min(left.oldest, right.oldest);
  const newest = Math.max(left.newest, right.newest);
  return oldest < newest ? null : { oldest, newest };
}

export function aliveIn({ published, removed }: Life, span: Span): Span | null {
  return overlap(span, {
    oldest: published ?? Infinity,
    newest: removed === null ? 0 : removed + 1,
  });
}

export function absenceOf(life: Life, span: Span): UnknownReason | null {
  if (aliveIn(life, span)) {
    return null;
  }
  return life.published !== null && life.published < span.newest ? 'notPublished' : 'withdrawn';
}

/** Why there is no total. */
export function missingIn(counter: Counter, span: Span): UnknownReason {
  const wasRead = within(counter, span).length > 0;
  return absenceOf(counter.life, span) ?? (wasRead ? 'firstReading' : 'notObserved');
}

export function within({ readings }: Counter, { oldest, newest }: Span): Reading[] {
  return readings.filter(({ ago }) => ago <= oldest && ago >= newest);
}

export function total(counter: Counter, span: Span): number | null {
  const read = within(counter, span);
  return read.some(({ from, gain }) => from !== null || gain !== 0)
    ? read.reduce((sum, { gain }) => sum + gain, 0)
    : null;
}

export function coveredBy({ ago, from }: Reading): Span {
  return { oldest: from === null ? ago : from - 1, newest: ago };
}

export function shareOf(reading: Reading, span: Span): number {
  const covered = coveredBy(reading);
  const shared = overlap(covered, span);
  return shared ? (reading.gain * lengthOf(shared)) / lengthOf(covered) : 0;
}

function matters(counter: Counter, gained: number, span: Span): boolean {
  return gained > Math.abs(total(counter, span) ?? 0) * NEGLIGIBLE;
}

export function isCarried({ ago, from, gain }: Reading): boolean {
  return gain !== 0 && from !== null && from > ago + 1;
}

/** Days ago of the oldest reading that the gains of the span are counted from, if before it. */
export function carriedInto(counter: Counter, span: Span): number | null {
  const older = within(counter, span).filter(
    (reading) => isCarried(reading) && coveredBy(reading).oldest > span.oldest,
  );
  const outside = older.reduce(
    (sum, reading) => sum + Math.abs(reading.gain - shareOf(reading, span)),
    0,
  );
  return matters(counter, outside, span) ? Math.max(...older.map(({ from }) => from ?? 0)) : null;
}

export function startsOn(counter: Counter, span: Span): number | null {
  const read = within(counter, span);
  const first = Math.max(...read.map(({ ago }) => ago));
  const discovered = read.filter(({ ago }) => ago === first).every(({ from }) => from === null);
  return read.length > 0 && discovered ? first : null;
}

export function isComplete(counter: Counter, span: Span): boolean {
  const later = counter.readings.filter(({ ago }) => ago < span.newest);
  const leaking = later.reduce((sum, reading) => sum + Math.abs(shareOf(reading, span)), 0);
  return (
    within(counter, span).length > 0 &&
    startsOn(counter, span) === null &&
    carriedInto(counter, span) === null &&
    !matters(counter, leaking, span) &&
    !stopsEarly(counter, span)
  );
}

function stopsEarly(counter: Counter, span: Span): boolean {
  const alive = aliveIn(counter.life, span);
  return !alive || Math.min(...within(counter, span).map(({ ago }) => ago)) > alive.newest;
}

export function unobservedDays(counter: Counter, span: Span): number {
  const alive = aliveIn(counter.life, span);
  const read = new Set(within(counter, span).map(({ ago }) => ago));
  if (!alive || read.size === 0) {
    return 0;
  }
  const known = { ...alive, oldest: startsOn(counter, span) ?? alive.oldest };
  return Math.max(0, lengthOf(known) - read.size);
}

/** Splits the readings covering several days evenly, when one of them goes beyond the span. */
function estimate(counter: Counter, span: Span): number | null {
  const concerned = counter.readings.filter((reading) => overlap(coveredBy(reading), span));
  const goesBeyond = concerned.some(
    (reading) => reading.gain !== 0 && Math.abs(shareOf(reading, span)) < Math.abs(reading.gain),
  );
  return goesBeyond ? concerned.reduce((sum, reading) => sum + shareOf(reading, span), 0) : null;
}

export function pointGain(
  counter: Counter,
  span: Span,
  running: { total: number },
  now: Date,
): PointGain {
  const gained = total(counter, span);
  const estimated = estimate(counter, span);
  if (gained === null) {
    const unknown = missingIn(counter, span);
    return { gained, unknown, cumulative: null, estimated, since: null, incomplete: false };
  }
  running.total += gained;
  const from = carriedInto(counter, span);
  return {
    gained,
    unknown: null,
    cumulative: running.total,
    estimated,
    since: from === null ? null : dayAt(from, now),
    incomplete: startsOn(counter, span) !== null || stopsEarly(counter, span),
  };
}
