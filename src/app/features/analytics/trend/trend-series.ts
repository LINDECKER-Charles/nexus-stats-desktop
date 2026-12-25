import type { AnalyticsSeries } from '../../../core/ipc/bindings/AnalyticsSeries';
import type { DayRange } from '../../../core/ipc/bindings/DayRange';
import type { Granularity } from '../../../core/ipc/bindings/Granularity';
import type { ModEvent } from '../../../core/ipc/bindings/ModEvent';
import type { PointGain } from '../../../core/ipc/bindings/PointGain';
import type { SeriesPoint } from '../../../core/ipc/bindings/SeriesPoint';
import type { UnknownReason } from '../../../core/ipc/bindings/UnknownReason';
import type { ChartPoint } from '../../../shared/bar-chart/chart-point';

export type TrendMetric = Exclude<keyof SeriesPoint, 'range' | 'inProgress'>;
export type TrendMode = 'gain' | 'total';

/** Beyond, an update of every mod would not fit in the tooltip. */
const MAX_EVENTS = 4;

export interface TrendLabels {
  axis(range: DayRange, granularity: Granularity): string;
  title(range: DayRange, granularity: Granularity): string;
  event(event: ModEvent): string;
  moreEvents(count: number): string;
  since(gained: number, day: string): string;
  read(gained: number): string;
  unknown(reason: UnknownReason): string;
  readonly inProgress: string;
  readonly incomplete: string;
}

export function trendPoints(
  { granularity, points }: AnalyticsSeries,
  metric: TrendMetric,
  mode: TrendMode,
  events: readonly ModEvent[],
  labels: TrendLabels,
): ChartPoint[] {
  return points.map((point) => {
    const gain = point[metric];
    const happened = events.filter(
      ({ day }) => day >= point.range.first && day <= point.range.last,
    );
    // A reading of several days is no peak: it is drawn as the days it covers.
    const estimated = mode === 'gain' && gain.estimated !== null;
    const base = {
      label: labels.axis(point.range, granularity),
      title: labels.title(point.range, granularity),
      value: mode === 'total' ? gain.cumulative : estimated ? gain.estimated : gain.gained,
      estimated,
      notes: [...readingOf(gain, estimated, labels), ...notesOf(point, metric, happened, labels)],
    };
    const marker = markerOf(happened);
    return {
      ...base,
      ...(gain.unknown && { unknown: labels.unknown(gain.unknown) }),
      ...(marker && { marker }),
    };
  });
}

/** The count that was read, when it is not the one that is drawn or not that of these days. */
function readingOf({ gained, since }: PointGain, estimated: boolean, labels: TrendLabels) {
  if (gained === null || (since === null && !estimated)) {
    return [];
  }
  return [since === null ? labels.read(gained) : labels.since(gained, since)];
}

function notesOf(
  point: SeriesPoint,
  metric: TrendMetric,
  events: readonly ModEvent[],
  labels: TrendLabels,
): string[] {
  const hidden = events.length - MAX_EVENTS;
  return [
    ...(point[metric].incomplete ? [labels.incomplete] : []),
    ...(point.inProgress ? [labels.inProgress] : []),
    ...events.slice(0, MAX_EVENTS).map((event) => labels.event(event)),
    ...(hidden > 0 ? [labels.moreEvents(hidden)] : []),
  ];
}

function markerOf(events: readonly ModEvent[]): ChartPoint['marker'] {
  if (events.length === 0) {
    return undefined;
  }
  return events.some((event) => event.kind === 'published') ? 'release' : 'update';
}
