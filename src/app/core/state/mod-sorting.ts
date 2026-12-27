import type { ModOverview } from '../ipc/bindings/ModOverview';
import type { ModRef } from '../ipc/bindings/ModRef';

export const MOD_SORTS = [
  'downloads',
  'endorsements',
  'downloadsToday',
  'endorsementsToday',
  'downloadsLast7Days',
  'endorsementsLast7Days',
  'posts',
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

/** Below every number typed, zero included: an unknown one comes last. */
const UNKNOWN = -1;

/** Names read from A to Z, everything else from the highest or most recent. */
function compare(sort: ModSort): (left: ModOverview, right: ModOverview) => number {
  switch (sort) {
    case 'name':
      return (left, right) => left.name.localeCompare(right.name);
    case 'updatedAt':
      return (left, right) => right.updatedAt.localeCompare(left.updatedAt);
    case 'posts':
      return (left, right) => (right.posts?.value ?? UNKNOWN) - (left.posts?.value ?? UNKNOWN);
    default:
      return (left, right) => right[sort] - left[sort];
  }
}

function named<T extends ModRef>(mods: readonly T[], search: string): T[] {
  const needle = search.trim().toLocaleLowerCase();
  return mods.filter((mod) => mod.name.toLocaleLowerCase().includes(needle));
}

export function queryMods(mods: readonly ModOverview[], query: ModQuery): ModOverview[] {
  return named(mods, query.search)
    .filter((mod) => query.game === null || mod.gameName === query.game)
    .sort(compare(query.sort));
}

/** The mods to choose from, by name. */
export function searchMods<T extends ModRef>(mods: readonly T[], search: string): T[] {
  return named(mods, search).sort((left, right) => left.name.localeCompare(right.name));
}
