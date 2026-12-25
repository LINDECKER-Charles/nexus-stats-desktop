import type { ModOverview } from '../ipc/bindings/ModOverview';

export const MOD_SORTS = [
  'downloads',
  'endorsements',
  'downloadsToday',
  'endorsementsToday',
  'downloadsLast7Days',
  'endorsementsLast7Days',
  'updatedAt',
  'name',
] as const;

export type ModSort = (typeof MOD_SORTS)[number];

export interface ModQuery {
  readonly search: string;
  /** `null` for every game. */
  readonly game: string | null;
  readonly sort: ModSort;
}

export const DEFAULT_MOD_QUERY: ModQuery = { search: '', game: null, sort: 'downloads' };

/** Names read from A to Z, everything else from the highest or most recent. */
function compare(sort: ModSort): (left: ModOverview, right: ModOverview) => number {
  switch (sort) {
    case 'name':
      return (left, right) => left.name.localeCompare(right.name);
    case 'updatedAt':
      return (left, right) => right.updatedAt.localeCompare(left.updatedAt);
    default:
      return (left, right) => right[sort] - left[sort];
  }
}

export function queryMods(mods: readonly ModOverview[], query: ModQuery): ModOverview[] {
  const needle = query.search.trim().toLocaleLowerCase();
  return mods
    .filter((mod) => query.game === null || mod.gameName === query.game)
    .filter((mod) => mod.name.toLocaleLowerCase().includes(needle))
    .sort(compare(query.sort));
}
