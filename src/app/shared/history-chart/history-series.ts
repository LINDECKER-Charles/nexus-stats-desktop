import { addDays } from '../../core/format/local-day';
import type { AccountDayPoint } from '../../core/ipc/bindings/AccountDayPoint';
import type { DayPoint } from '../../core/ipc/bindings/DayPoint';
import type { Metric } from '../../core/ipc/bindings/Metric';
import type { MonthPoint } from '../../core/ipc/bindings/MonthPoint';
import type { PostsDayPoint } from '../../core/ipc/bindings/PostsDayPoint';
import type { ChartPoint } from '../bar-chart/chart-point';

export type HistoryRange = 'days' | 'months';
export type AccountMetric = 'kudos' | 'profileViews';
export type HistoryMetric = Metric | 'uniqueDownloads' | 'posts' | AccountMetric;

/** Which figures come on top of the downloads and endorsements of each day. */
export interface KnownHistory {
  /** Nexus Mods only gives kudos and views for the whole account. */
  readonly account?: boolean;
  /** Typed mod by mod. */
  readonly posts?: boolean;
}

/** Nexus Mods publishes months of downloads only. */
export function metricsOf(range: HistoryRange, known: KnownHistory): readonly HistoryMetric[] {
  if (range === 'months') {
    return ['downloads', 'uniqueDownloads'];
  }
  return [
    'downloads',
    'endorsements',
    ...(known.account ? (['kudos', 'profileViews'] as const) : []),
    ...(known.posts ? (['posts'] as const) : []),
  ];
}

export function isAccountMetric(metric: HistoryMetric): metric is AccountMetric {
  return metric === 'kudos' || metric === 'profileViews';
}

export interface PointLabels {
  shortDay(day: string): string;
  longDay(day: string): string;
  month(year: number, month: number): string;
}

export interface PostsLabels extends PointLabels {
  countedSince(day: string): string;
  notTyped(): string;
}

export function dailySeries(
  history: readonly DayPoint[],
  metric: HistoryMetric,
  labels: PointLabels,
): ChartPoint[] {
  return history.map((point) => ({
    label: labels.shortDay(point.day),
    title: labels.longDay(point.day),
    value: metric === 'endorsements' ? point.endorsements : point.downloads,
  }));
}

export function accountSeries(
  history: readonly AccountDayPoint[],
  metric: AccountMetric,
  labels: PointLabels,
): ChartPoint[] {
  return history.map(({ day, gains }) => ({
    label: labels.shortDay(day),
    title: labels.longDay(day),
    value: gains?.[metric] ?? null,
  }));
}

/** Numbers are typed now and then: a gain says how far it goes back, unless it is to the day before. */
export function postsSeries(history: readonly PostsDayPoint[], labels: PostsLabels): ChartPoint[] {
  return history.map(({ day, gain }) => {
    const point = { label: labels.shortDay(day), title: labels.longDay(day) };
    if (gain === null) {
      return { ...point, value: null, unknown: labels.notTyped() };
    }
    return gain.since === addDays(day, -1)
      ? { ...point, value: gain.amount }
      : { ...point, value: gain.amount, notes: [labels.countedSince(gain.since)] };
  });
}

export function monthlySeries(
  months: readonly MonthPoint[],
  metric: HistoryMetric,
  labels: PointLabels,
): ChartPoint[] {
  return months.map((point) => {
    const label = labels.month(point.year, point.month);
    const value = metric === 'uniqueDownloads' ? point.uniqueDownloads : point.downloads;
    return { label, title: label, value };
  });
}

/** `null` when nothing was observed at all. */
export function seriesTotal(points: readonly ChartPoint[]): number | null {
  const observed = points.map((point) => point.value).filter((value) => value !== null);
  return observed.length === 0 ? null : observed.reduce((total, value) => total + value, 0);
}
