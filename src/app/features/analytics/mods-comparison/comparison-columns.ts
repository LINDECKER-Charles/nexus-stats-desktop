import type { TranslationKey } from '../../../core/i18n/translation-key';
import type { ModAnalytics } from '../../../core/ipc/bindings/ModAnalytics';

export type ComparisonColumn = Exclude<
  keyof ModAnalytics,
  'mod' | 'category' | 'archived' | 'createdAt' | 'downloadsSince' | 'knownFrom'
>;
export type ComparisonSort = ComparisonColumn | 'name';

export interface ColumnSpec {
  readonly key: ComparisonColumn;
  readonly label: TranslationKey;
  readonly kind: 'gain' | 'total' | 'percent' | 'average' | 'days';
  /** The higher, the sooner the column goes when the table gets narrow. */
  readonly priority: 1 | 2 | 3 | 4;
}

export const COLUMNS: readonly ColumnSpec[] = [
  { key: 'downloadsGained', label: 'analytics.mods.downloadsGained', kind: 'gain', priority: 1 },
  {
    key: 'endorsementsGained',
    label: 'analytics.mods.endorsementsGained',
    kind: 'gain',
    priority: 2,
  },
  { key: 'downloadsTotal', label: 'analytics.mods.downloadsTotal', kind: 'total', priority: 2 },
  { key: 'totalShare', label: 'analytics.mods.totalShare', kind: 'percent', priority: 4 },
  {
    key: 'endorsementsTotal',
    label: 'analytics.mods.endorsementsTotal',
    kind: 'total',
    priority: 4,
  },
  { key: 'endorsementRate', label: 'analytics.mods.endorsementRate', kind: 'percent', priority: 3 },
  { key: 'downloadsPerDay', label: 'analytics.mods.downloadsPerDay', kind: 'average', priority: 3 },
  { key: 'ageDays', label: 'analytics.mods.age', kind: 'days', priority: 4 },
];

/** Names read from A to Z, everything else from the highest. Unknown values go last. */
export function sortRows(rows: readonly ModAnalytics[], sort: ComparisonSort): ModAnalytics[] {
  const byName = (left: ModAnalytics, right: ModAnalytics) =>
    left.mod.name.localeCompare(right.mod.name);
  return rows.toSorted((left, right) => {
    if (sort === 'name') {
      return byName(left, right);
    }
    const [first, second] = [left[sort], right[sort]];
    if (first === second) {
      return byName(left, right);
    }
    return first === null ? 1 : second === null ? -1 : second - first;
  });
}
