import type { AnalyticsPeriod } from '../../../core/ipc/bindings/AnalyticsPeriod';
import type { DayRange } from '../../../core/ipc/bindings/DayRange';

export const PERIOD_CHOICES = ['days7', 'days30', 'days90', 'year', 'all', 'custom'] as const;

export type PeriodChoice = (typeof PERIOD_CHOICES)[number];

const DAYS: Partial<Record<PeriodChoice, number>> = { days7: 7, days30: 30, days90: 90 };

/** Nexus Mods opened that year. Also leaves out the years a date field reports while typing. */
export const FIRST_DAY = '2001-01-01';

export function choiceOf(period: AnalyticsPeriod): PeriodChoice {
  if (period.type !== 'days') {
    return period.type;
  }
  return PERIOD_CHOICES.find((choice) => DAYS[choice] === period.count) ?? 'days30';
}

/** @param shown The period on screen, from which free dates start. */
export function periodOf(choice: PeriodChoice, shown: DayRange): AnalyticsPeriod {
  switch (choice) {
    case 'year':
    case 'all':
      return { type: choice };
    case 'custom':
      return { type: 'custom', ...shown };
    default:
      return { type: 'days', count: DAYS[choice] ?? 30 };
  }
}

/** What prevents two dates from making a period: one of them, or their order. */
export type RangeProblem = keyof DayRange | 'order';

export function rangeProblem({ first, last }: DayRange, today: string): RangeProblem | null {
  if (first < FIRST_DAY || first > today) {
    return 'first';
  }
  if (last < FIRST_DAY || last > today) {
    return 'last';
  }
  return first <= last ? null : 'order';
}
