import { addDays } from '../../../core/format/local-day';
import type { AccountGains } from '../../../core/ipc/bindings/AccountGains';
import type { DailySummary } from '../../../core/ipc/bindings/DailySummary';
import type { DayTotals } from '../../../core/ipc/bindings/DayTotals';
import type { ModDayStats } from '../../../core/ipc/bindings/ModDayStats';

/** Gains that go back further than the day before: nobody read, or typed, a number meanwhile. */
export interface CatchUp {
  readonly key:
    | 'summary.downloadsSince'
    | 'summary.accountSince'
    | 'summary.everythingSince'
    | 'summary.postsSince';
  readonly since: string;
}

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

/** The same for the counters of the account. */
export function compareAccount({
  accountGains,
  previousAccountGains,
}: DailySummary): Omit<AccountGains, 'since'> | null {
  if (accountGains === null || previousAccountGains === null) {
    return null;
  }
  return {
    kudos: accountGains.kudos - previousAccountGains.kudos,
    profileViews: accountGains.profileViews - previousAccountGains.profileViews,
  };
}

export function catchUpsOf(summary: DailySummary, postsShown: boolean): CatchUp[] {
  const since = postsShown ? summary.posts?.gain?.since : undefined;
  return [
    ...syncCatchUps(summary),
    ...(since === undefined || since === addDays(summary.day, -1)
      ? []
      : [{ key: 'summary.postsSince', since } as const]),
  ];
}

/** Both kinds of counters are read together, so a single sentence is nearly always enough. */
function syncCatchUps({ downloadsSince, accountGains }: DailySummary): CatchUp[] {
  const accountSince = accountGains?.since ?? null;
  if (downloadsSince !== null && downloadsSince === accountSince) {
    return [{ key: 'summary.everythingSince', since: downloadsSince }];
  }
  return [
    ...(downloadsSince === null
      ? []
      : [{ key: 'summary.downloadsSince', since: downloadsSince } as const]),
    ...(accountSince === null
      ? []
      : [{ key: 'summary.accountSince', since: accountSince } as const]),
  ];
}
