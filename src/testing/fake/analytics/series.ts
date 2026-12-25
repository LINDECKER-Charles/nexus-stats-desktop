import { addDays, parseLocalDay, toLocalDay } from '../../../app/core/format/local-day';
import type { AnalyticsSeries } from '../../../app/core/ipc/bindings/AnalyticsSeries';
import type { DayRange } from '../../../app/core/ipc/bindings/DayRange';
import type { Granularity } from '../../../app/core/ipc/bindings/Granularity';
import type { SeriesPoint } from '../../../app/core/ipc/bindings/SeriesPoint';
import { type Coverage, pointGiven } from './coverage';
import { pointGain } from './figures';
import { type AccountHistory, agoOf, type Counter } from './history';

export type Sources = AccountHistory & {
  readonly downloads: Counter;
  readonly endorsements: Coverage;
};

function lastDay(day: string, granularity: Granularity): string {
  const date = parseLocalDay(day);
  switch (granularity) {
    case 'day':
      return day;
    case 'week':
      return addDays(day, (7 - date.getDay()) % 7);
    case 'month':
      return toLocalDay(new Date(date.getFullYear(), date.getMonth() + 1, 0));
  }
}

function steps(range: DayRange, granularity: Granularity): DayRange[] {
  const result: DayRange[] = [];
  for (let first = range.first; first <= range.last;) {
    const end = lastDay(first, granularity);
    const last = end < range.last ? end : range.last;
    result.push({ first, last });
    first = addDays(last, 1);
  }
  return result;
}

function offered(days: number): Granularity[] {
  const day: Granularity[] = days <= 124 ? ['day'] : [];
  const week: Granularity[] = days >= 14 && days <= 868 ? ['week'] : [];
  return [...day, ...week, ...(days >= 60 ? (['month'] as const) : [])];
}

export function seriesOf(range: DayRange, sources: Sources, now: Date): AnalyticsSeries[] {
  const today = toLocalDay(now);
  return offered(agoOf(range.first, now) - agoOf(range.last, now) + 1).map((granularity) => {
    const running = {
      downloads: { total: 0 },
      endorsements: { total: 0 },
      uniqueDownloads: { total: 0 },
      kudos: { total: 0 },
      profileViews: { total: 0 },
    };
    const points = steps(range, granularity).map((step): SeriesPoint => {
      const span = { oldest: agoOf(step.first, now), newest: agoOf(step.last, now) };
      const gain = (key: Exclude<keyof Sources, 'endorsements'>) =>
        pointGain(sources[key], span, running[key], now);
      return {
        range: step,
        inProgress: step.last === today,
        downloads: gain('downloads'),
        endorsements: pointGiven(sources.endorsements, span, running.endorsements),
        uniqueDownloads: gain('uniqueDownloads'),
        kudos: gain('kudos'),
        profileViews: gain('profileViews'),
      };
    });
    return { granularity, points };
  });
}
