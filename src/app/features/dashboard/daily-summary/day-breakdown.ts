import type { DailySummary } from '../../../core/ipc/bindings/DailySummary';
import type { DayTotals } from '../../../core/ipc/bindings/DayTotals';
import type { ModDayStats } from '../../../core/ipc/bindings/ModDayStats';

export interface DayBreakdown {
  /** Mods whose counters moved, in the order of the summary. */
  readonly active: ModDayStats[];
  readonly quiet: ModDayStats[];
}

export function splitByActivity(mods: readonly ModDayStats[]): DayBreakdown {
  // Counters can go down when Nexus Mods corrects them: that is a change too.
  const moved = (mod: ModDayStats): boolean =>
    mod.downloadsGained !== 0 || mod.endorsementsGained !== 0;
  return { active: mods.filter(moved), quiet: mods.filter((mod) => !moved(mod)) };
}

/** Difference with the previous day, `null` unless both days were observed. */
export function compareTotals(summary: DailySummary): DayTotals | null {
  const { observed, totals, previousTotals } = summary;
  if (!observed || previousTotals === null) {
    return null;
  }
  return {
    downloads: totals.downloads - previousTotals.downloads,
    endorsements: totals.endorsements - previousTotals.endorsements,
    activeMods: totals.activeMods - previousTotals.activeMods,
  };
}
