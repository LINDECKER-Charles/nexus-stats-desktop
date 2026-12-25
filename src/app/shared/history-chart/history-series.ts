import type { DayPoint } from '../../core/ipc/bindings/DayPoint';
import type { Metric } from '../../core/ipc/bindings/Metric';
import type { MonthPoint } from '../../core/ipc/bindings/MonthPoint';
import type { ChartPoint } from '../bar-chart/chart-point';

export type HistoryRange = 'days' | 'months';
export type HistoryMetric = Metric | 'uniqueDownloads';

/** Nexus Mods publishes no monthly endorsements, and no daily unique downloads. */
export const METRICS_BY_RANGE: Readonly<Record<HistoryRange, readonly HistoryMetric[]>> = {
  days: ['downloads', 'endorsements'],
  months: ['downloads', 'uniqueDownloads'],
};

export interface PointLabels {
  shortDay(day: string): string;
  longDay(day: string): string;
  month(year: number, month: number): string;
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
