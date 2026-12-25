import { addDays } from '../../../core/format/local-day';

export interface DayBounds {
  readonly firstDay: string;
  readonly lastDay: string;
}

export interface DayNavigation {
  /** `null` when there is nothing further in that direction. */
  readonly previous: string | null;
  readonly next: string | null;
  /** The most recent day, `null` when it is already displayed. */
  readonly latest: string | null;
}

/** Days are `YYYY-MM-DD`, which sort like dates. */
export function dayNavigation(day: string, bounds: DayBounds): DayNavigation {
  return {
    previous: day > bounds.firstDay ? addDays(day, -1) : null,
    next: day < bounds.lastDay ? addDays(day, 1) : null,
    latest: day === bounds.lastDay ? null : bounds.lastDay,
  };
}
