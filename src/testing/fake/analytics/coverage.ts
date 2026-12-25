import type { PointGain } from '../../../app/core/ipc/bindings/PointGain';
import { absenceOf, aliveIn, overlap, type Span } from './figures';
import { type GivenEndorsement, type Life, lifeOf, type ModHistory } from './history';

/** What can be said of the endorsements of a period. */
export interface Coverage {
  readonly known: Span | null;
  /** Set when older endorsements exist that are not known, and the period may hold some. */
  readonly limitedTo: number | null;
  readonly loading: boolean;
  readonly unreadMods: number;
  /** Those of the mods that are not left out. */
  readonly given: readonly GivenEndorsement[];
  readonly includes: (uid: string) => boolean;
  readonly life: Life;
}

const isRemoved = ({ mod }: ModHistory) => mod.seed.oddities?.removed !== undefined;

/** A mod that was removed will never be completed: it only sets the limit when no other does. */
export function knownFrom(histories: readonly ModHistory[]): number | null {
  const read = histories.filter(({ mod }) => !mod.seed.oddities?.unread);
  const remaining = read.filter((history) => !isRemoved(history));
  const limits = (remaining.length > 0 ? remaining : read).flatMap(
    ({ endorsedFrom }) => endorsedFrom ?? [],
  );
  return limits.length === 0 ? null : Math.min(...limits);
}

export function coverageOf(histories: readonly ModHistory[], span: Span): Coverage {
  const concerned = histories.filter(({ mod }) => (mod.seed.oddities?.removed ?? -1) < span.oldest);
  const limit = knownFrom(concerned);
  const oldest = Math.min(span.oldest, limit ?? span.oldest);
  const included = histories.filter(
    ({ mod, endorsedFrom }) =>
      !mod.seed.oddities?.unread && (endorsedFrom === null || endorsedFrom >= oldest),
  );
  const read = included.filter((history) => concerned.includes(history));
  const uids = new Set(included.map(({ mod }) => mod.ref.uid));
  const life = lifeOf(histories);
  const alive = aliveIn(life, span);
  const reached = alive && { oldest, newest: alive.newest };
  return {
    known: read.length > 0 && reached && reached.oldest >= reached.newest ? reached : null,
    limitedTo: limit !== null && limit <= span.oldest ? limit : null,
    loading: read.some((history) => history.endorsedFrom !== null && !isRemoved(history)),
    unreadMods: concerned.length - read.length,
    given: included.flatMap(({ given }) => given),
    includes: (uid) => uids.has(uid),
    life,
  };
}

export function isCovered({ known, unreadMods }: Coverage, span: Span): boolean {
  return unreadMods === 0 && isWhole(known, span);
}

function isWhole(known: Span | null, { oldest, newest }: Span): boolean {
  return known !== null && known.oldest >= oldest && known.newest <= newest;
}

export function givenIn({ given }: Coverage, span: Span | null): GivenEndorsement[] {
  return span ? given.filter(({ ago }) => ago <= span.oldest && ago >= span.newest) : [];
}

export function pointGiven(coverage: Coverage, span: Span, running: { total: number }): PointGain {
  const nothing = { cumulative: null, estimated: null, since: null, incomplete: false };
  const alive = aliveIn(coverage.life, span);
  const known = alive && coverage.known && overlap(coverage.known, alive);
  if (!known) {
    const unknown = absenceOf(coverage.life, span) ?? 'notCovered';
    return { ...nothing, gained: null, unknown };
  }
  const gained = givenIn(coverage, known).length;
  running.total += gained;
  const incomplete = !isWhole(coverage.known, alive);
  return { ...nothing, gained, unknown: null, cumulative: running.total, incomplete };
}
