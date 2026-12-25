import { addDays, toLocalDay } from '../../core/format/local-day';
import type { ActivityItem } from '../../core/ipc/bindings/ActivityItem';

export type DayName = 'today' | 'yesterday';

export interface ActivityDay {
  /** `YYYY-MM-DD`, local calendar. */
  readonly day: string;
  /** `null` for the days that are only known by their date. */
  readonly name: DayName | null;
  readonly items: readonly ActivityItem[];
}

function nameOf(day: string, today: string): DayName | null {
  if (day === today) {
    return 'today';
  }
  return day === addDays(today, -1) ? 'yesterday' : null;
}

/** @param items most recent first; that order is kept. */
export function groupByDay(items: readonly ActivityItem[], today: string): ActivityDay[] {
  const days = new Map<string, ActivityItem[]>();
  for (const item of items) {
    const day = toLocalDay(new Date(item.occurredAt));
    const known = days.get(day);
    if (known) {
      known.push(item);
    } else {
      days.set(day, [item]);
    }
  }
  return [...days].map(([day, grouped]) => ({ day, name: nameOf(day, today), items: grouped }));
}
