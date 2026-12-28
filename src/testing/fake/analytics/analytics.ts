import { addDays, toLocalDay } from '../../../app/core/format/local-day';
import type { AccountAnalytics } from '../../../app/core/ipc/bindings/AccountAnalytics';
import type { AccountCounter } from '../../../app/core/ipc/bindings/AccountCounter';
import type { Analytics } from '../../../app/core/ipc/bindings/Analytics';
import type { AnalyticsCoverage } from '../../../app/core/ipc/bindings/AnalyticsCoverage';
import type { AnalyticsPeriod } from '../../../app/core/ipc/bindings/AnalyticsPeriod';
import type { AnalyticsQuery } from '../../../app/core/ipc/bindings/AnalyticsQuery';
import type { DayRange } from '../../../app/core/ipc/bindings/DayRange';
import type { FakeWorld } from '../world';
import { type Coverage, coverageOf, knownFrom } from './coverage';
import { analyticsMonths, breakdownsOf, endorsersOf, eventsOf, modRows, timingOf } from './details';
import {
  absenceOf,
  carriedInto,
  type Compared,
  lengthOf,
  type Span,
  startsOn,
  unobservedDays,
} from './figures';
import {
  accountHistory,
  type AccountHistory,
  agoOf,
  type Counter,
  dayAt,
  downloadsOf,
  type Life,
  lifeOf,
  modHistories,
  type ModHistory,
  rangeAt,
} from './history';
import { seriesOf } from './series';
import { comparedGain, summaryOf } from './summary';
import { effectsOf } from './updates';

function rangeOf(period: AnalyticsPeriod, firstKnown: string, today: string): DayRange {
  switch (period.type) {
    case 'days':
      return { first: addDays(today, 1 - period.count), last: today };
    case 'year':
      return { first: addDays(today, -364), last: today };
    case 'all':
      return { first: firstKnown, last: today };
    case 'custom':
      return { first: period.first, last: period.last < today ? period.last : today };
  }
}

function firstKnownOf(histories: readonly ModHistory[]): number {
  const read = histories.flatMap(({ readings }) => readings.map(({ ago }) => ago));
  const given = histories
    .filter(({ endorsedFrom }) => endorsedFrom === null)
    .flatMap((history) => history.given.map(({ ago }) => ago));
  return Math.max(0, ...read, knownFrom(histories) ?? Math.max(0, ...given));
}

function comparedOf(period: AnalyticsPeriod, span: Span): Compared {
  if (period.type === 'all') {
    return 'noPreviousPeriod';
  }
  const current = { ...span, newest: Math.max(span.newest, 1) };
  if (current.oldest < current.newest) {
    return 'noCompleteDay';
  }
  const length = lengthOf(current);
  return {
    current,
    previous: { oldest: current.oldest + length, newest: current.newest + length },
  };
}

function compareWithin(life: Life, compared: Compared): Compared {
  if (typeof compared === 'string') {
    return compared;
  }
  return life.removed !== null && life.removed >= compared.current.newest
    ? 'withdrawn'
    : (absenceOf(life, compared.previous) ?? compared);
}

function describe(
  downloads: Counter,
  coverage: Coverage,
  span: Span,
  now: Date,
): AnalyticsCoverage {
  const dated = (ago: number | null) => (ago === null ? null : dayAt(ago, now));
  const start = startsOn(downloads, span);
  const { removed } = downloads.life;
  return {
    downloadsFrom: dated(start !== null && start < span.oldest ? start : null),
    downloadsSince: dated(carriedInto(downloads, span)),
    unobservedDays: unobservedDays(downloads, span),
    readUntil: null,
    withdrawnOn: dated(removed !== null && removed >= span.newest ? removed : null),
    endorsementsFrom: dated(coverage.limitedTo),
    endorsementsLoading: coverage.loading,
    unreadMods: coverage.unreadMods,
  };
}

function accountOf(
  world: FakeWorld,
  counters: AccountHistory,
  span: Span,
  compared: Compared,
  now: Date,
): AccountAnalytics {
  const counter = (key: keyof AccountHistory): AccountCounter => {
    const start = startsOn(counters[key], span);
    return {
      total: world.account[key],
      gained: comparedGain(counters[key], span, compared),
      from: start !== null && start < span.oldest ? dayAt(start, now) : null,
    };
  };
  return {
    uniqueDownloads: counter('uniqueDownloads'),
    kudos: counter('kudos'),
    profileViews: counter('profileViews'),
    monthly: analyticsMonths(world, now),
    monthlyLoading: world.scenario === 'edge-cases',
  };
}

export function analytics(world: FakeWorld, query: AnalyticsQuery, now: Date): Analytics {
  const histories = modHistories(world, query.scope, now);
  const downloads = downloadsOf(histories);
  const range = rangeOf(query.period, dayAt(firstKnownOf(histories), now), toLocalDay(now));
  const span = { oldest: agoOf(range.first, now), newest: agoOf(range.last, now) };
  const ofAccount = comparedOf(query.period, span);
  const compared = compareWithin(lifeOf(histories), ofAccount);
  const days = typeof compared === 'string' ? null : compared;
  const coverage = coverageOf(histories, span);
  const counters = accountHistory(world, now);
  const mods = modRows(histories, coverage, span, now);
  const allEvents = eventsOf(world, histories, now);
  const events = allEvents.filter(({ day }) => day >= range.first && day <= range.last);
  return {
    range,
    comparedRange: rangeAt(days?.current, now),
    previousRange: rangeAt(days?.previous, now),
    coverage: describe(downloads, coverage, span, now),
    summary: summaryOf(
      downloads,
      coverage,
      days && coverageOf(histories, days.previous),
      span,
      compared,
      now,
    ),
    series: seriesOf(range, { ...counters, downloads, endorsements: coverage }, now),
    events,
    mods,
    breakdowns: breakdownsOf(mods),
    timing: timingOf(coverage),
    endorsers: endorsersOf(coverage),
    updates: effectsOf(events, allEvents, histories, now),
    updatesTotal: events.filter((event) => event.kind === 'updated').length,
    account: accountOf(world, counters, span, ofAccount, now),
    videos: [],
  };
}
