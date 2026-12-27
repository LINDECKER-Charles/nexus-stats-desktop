import { addDays } from '../../../core/format/local-day';
import type { VideoCounter } from '../../../core/ipc/bindings/VideoCounter';
import type { VideoDay } from '../../../core/ipc/bindings/VideoDay';
import type { ChartPoint } from '../../../shared/bar-chart/chart-point';

/** Beyond, bars would be too thin on a phone. */
const MAX_DAYS = 90;

/** What each bar is: a gain given by the platform, or the value at the end of the day. */
export type SeriesKind = 'gained' | 'total';

export interface SeriesLabels {
  shortDay(day: string): string;
  longDay(day: string): string;
  /** Why a day has no value. */
  unknown(kind: SeriesKind): string;
}

export interface VideoSeries {
  readonly kind: SeriesKind;
  /** Oldest first, every day of the calendar being there. Empty when nothing is known. */
  readonly points: readonly ChartPoint[];
}

function valueOf({ gained, totals }: VideoDay, kind: SeriesKind, counter: VideoCounter) {
  return kind === 'gained' ? (gained?.[counter] ?? null) : totals[counter];
}

/**
 * Gains are never computed here: they are those of the platform, or there are none.
 *
 * @param days those with a figure, oldest first.
 */
export function videoSeries(
  days: readonly VideoDay[],
  counter: VideoCounter,
  labels: SeriesLabels,
): VideoSeries {
  const kind = days.some((day) => valueOf(day, 'gained', counter) !== null) ? 'gained' : 'total';
  const values = new Map(days.map((day) => [day.day, valueOf(day, kind, counter)]));
  const known = days.filter(({ day }) => values.get(day) !== null);
  // The latest days are kept without a gain: they say that it is still to come.
  const last = days.at(-1)?.day;
  const first = known[0]?.day;
  const points: ChartPoint[] = [];
  if (first === undefined || last === undefined) {
    return { kind, points };
  }
  for (let day = last; day >= first && points.length < MAX_DAYS; day = addDays(day, -1)) {
    const point = { label: labels.shortDay(day), title: labels.longDay(day) };
    const value = values.get(day) ?? null;
    points.unshift(
      value === null ? { ...point, value, unknown: labels.unknown(kind) } : { ...point, value },
    );
  }
  return { kind, points };
}
