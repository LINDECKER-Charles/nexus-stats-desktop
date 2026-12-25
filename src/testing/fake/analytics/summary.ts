import type { AnalyticsSummary } from '../../../app/core/ipc/bindings/AnalyticsSummary';
import type { Figure } from '../../../app/core/ipc/bindings/Figure';
import type { UnknownReason } from '../../../app/core/ipc/bindings/UnknownReason';
import { type Coverage, givenIn, isCovered } from './coverage';
import {
  carriedInto,
  type Compared,
  coveredBy,
  figure,
  isCarried,
  isComplete,
  type Known,
  missingIn,
  overlap,
  shareOf,
  type Span,
  startsOn,
  total,
  unobservedDays,
  within,
} from './figures';
import { type Counter, dayAt, rangeAt } from './history';

type Sides = readonly [number, number] | UnknownReason;

function comparable(counter: Counter, compared: Compared): Compared {
  if (typeof compared === 'string') {
    return compared;
  }
  const { current, previous } = compared;
  if (total(counter, previous) === null) {
    return missingIn(counter, previous);
  }
  return isComplete(counter, current) && isComplete(counter, previous) ? compared : 'incomplete';
}

function sidesOf(compared: Compared, value: (span: Span) => Known): Sides {
  if (typeof compared === 'string') {
    return compared;
  }
  const current = value(compared.current);
  const previous = value(compared.previous);
  return typeof current === 'string'
    ? current
    : typeof previous === 'string'
      ? previous
      : [current, previous];
}

const baseOf = (sides: Sides) => (typeof sides === 'string' ? 0 : sides[1]);

export function comparedGain(counter: Counter, span: Span, compared: Compared): Figure {
  const gained = (over: Span): Known => total(counter, over) ?? missingIn(counter, over);
  const sides = sidesOf(comparable(counter, compared), gained);
  return figure(gained(span), sides, baseOf(sides));
}

function average(counter: Counter, span: Span) {
  const over = { ...span, newest: Math.max(span.newest, 1) };
  const followed = counter.readings.filter(
    (reading) =>
      reading.ago > 0 && reading.from !== null && overlap(coveredBy(reading), over) !== null,
  );
  const days = new Set<number>();
  for (const reading of followed) {
    const shared = overlap(coveredBy(reading), over);
    for (let ago = shared?.newest ?? 1; ago <= (shared?.oldest ?? 0); ago++) {
      days.add(ago);
    }
  }
  const gained = followed.reduce((sum, reading) => sum + shareOf(reading, over), 0);
  return days.size === 0
    ? null
    : { gained, days: days.size, perDay: gained / days.size, since: carriedInto(counter, over) };
}

function best(counter: Counter, span: Span): { ago: number; gain: number } | null {
  const days = new Map<number, { own: number; carried: number }>();
  for (const reading of within(counter, span)) {
    const day = days.get(reading.ago) ?? { own: 0, carried: 0 };
    day[isCarried(reading) ? 'carried' : 'own'] += reading.gain;
    days.set(reading.ago, day);
  }
  return (
    [...days]
      .filter(([, { own, carried }]) => own > 0 && Math.abs(carried) <= own)
      .map(([ago, { own }]) => ({ ago, gain: own }))
      .sort((left, right) => right.gain - left.gain || right.ago - left.ago)[0] ?? null
  );
}

/** Endorsements per download over the days for which both are known. */
function rateOf(downloads: Counter, coverage: Coverage, span: Span): { rate: Known; days?: Span } {
  const known = coverage.known && overlap(coverage.known, span);
  if (!known || coverage.unreadMods > 0) {
    return { rate: 'notCovered' };
  }
  const start = startsOn(downloads, span);
  const days = { ...known, oldest: Math.min(known.oldest, start === null ? Infinity : start - 1) };
  const gained = total(downloads, days);
  if (gained === null) {
    return { rate: missingIn(downloads, span) };
  }
  if (!isComplete(downloads, days)) {
    return { rate: 'incomplete' };
  }
  return gained < 50 ? { rate: 'tooFew' } : { rate: givenIn(coverage, days).length / gained, days };
}

type Average = Pick<AnalyticsSummary, 'downloadsPerDay' | 'measuredDays' | 'measuredSince'>;

function averageOf(downloads: Counter, span: Span, followed: Compared, now: Date): Average {
  const measured = average(downloads, span);
  const known: Known =
    total(downloads, span) === null
      ? missingIn(downloads, span)
      : (measured?.perDay ?? 'noCompleteDay');
  const base =
    typeof followed === 'string' ? 0 : (average(downloads, followed.previous)?.gained ?? 0);
  const since = measured?.since ?? null;
  return {
    downloadsPerDay: figure(
      known,
      sidesOf(followed, (over) => average(downloads, over)?.perDay ?? 'noCompleteDay'),
      base,
    ),
    measuredDays: measured?.days ?? 0,
    measuredSince: since === null ? null : dayAt(since, now),
  };
}

type BestDay = Pick<AnalyticsSummary, 'bestDay' | 'bestDayOn'>;

function bestDayOf(downloads: Counter, span: Span, followed: Compared, now: Date): BestDay {
  const isDaily = (over: Span) => unobservedDays(downloads, over) === 0;
  const daily =
    typeof followed === 'string' || (isDaily(followed.current) && isDaily(followed.previous))
      ? followed
      : 'incomplete';
  const sides = sidesOf(daily, (over) => best(downloads, over)?.gain ?? 0);
  const top = best(downloads, span);
  const none = within(downloads, span).some(({ gain }) => gain > 0) ? 'incomplete' : 'noGain';
  const known: Known =
    total(downloads, span) === null ? missingIn(downloads, span) : (top?.gain ?? none);
  return {
    bestDay: figure(known, sides, baseOf(sides)),
    bestDayOn: top && dayAt(top.ago, now),
  };
}

type Endorsed = Pick<AnalyticsSummary, 'endorsements' | 'endorsementRate' | 'endorsementRateRange'>;

/** @param previous Coverage of the period before, `null` when nothing is compared. */
function endorsedOf(
  downloads: Counter,
  coverage: Coverage,
  previous: Coverage | null,
  span: Span,
  compared: Compared,
  now: Date,
): Endorsed {
  const isKnown =
    typeof compared === 'string' ||
    (isCovered(coverage, compared.current) &&
      previous !== null &&
      isCovered(previous, compared.previous));
  const covered = isKnown ? compared : 'notCovered';
  const at = (over: Span) =>
    typeof compared !== 'string' && over === compared.previous && previous ? previous : coverage;
  const given = sidesOf(covered, (over) => givenIn(at(over), over).length);
  const followed = typeof covered === 'string' ? covered : comparable(downloads, compared);
  const rates = sidesOf(followed, (over) => rateOf(downloads, at(over), over).rate);
  const { rate, days } = rateOf(downloads, coverage, span);
  const count = coverage.known ? givenIn(coverage, coverage.known).length : 'notCovered';
  return {
    endorsements: figure(count, given, baseOf(given)),
    endorsementRate: figure(rate, rates, baseOf(given)),
    endorsementRateRange: rangeAt(days, now),
  };
}

export function summaryOf(
  downloads: Counter,
  coverage: Coverage,
  previousCoverage: Coverage | null,
  span: Span,
  compared: Compared,
  now: Date,
): AnalyticsSummary {
  const followed = comparable(downloads, compared);
  return {
    downloads: comparedGain(downloads, span, compared),
    ...endorsedOf(downloads, coverage, previousCoverage, span, compared, now),
    ...averageOf(downloads, span, followed, now),
    ...bestDayOf(downloads, span, followed, now),
  };
}
