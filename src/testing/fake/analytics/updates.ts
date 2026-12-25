import type { Figure } from '../../../app/core/ipc/bindings/Figure';
import type { ModEvent } from '../../../app/core/ipc/bindings/ModEvent';
import type { UnknownReason } from '../../../app/core/ipc/bindings/UnknownReason';
import type { UpdateEffect } from '../../../app/core/ipc/bindings/UpdateEffect';
import { coverageOf, givenIn } from './coverage';
import { figure, isComplete, type Known, type Span, total } from './figures';
import { agoOf, downloadsOf, type ModHistory } from './history';

const MAX_UPDATES = 20;
const MIN_DAYS = 3;
const MAX_DAYS = 7;

interface Sides {
  readonly before: Span;
  readonly after: Span;
}

function sidesOf({ mod }: ModHistory, ago: number): Sides | UnknownReason {
  const removed = mod.seed.oddities?.removed;
  const sinceRelease = mod.seed.age - ago - 1;
  const sinceUpdate = ago - (removed ?? 0);
  if (sinceRelease < MIN_DAYS) {
    return 'tooCloseToRelease';
  }
  if (sinceUpdate < MIN_DAYS) {
    return removed === undefined ? 'tooRecent' : 'withdrawn';
  }
  const days = Math.min(sinceRelease, sinceUpdate, MAX_DAYS);
  return {
    before: { oldest: ago + days, newest: ago + 1 },
    after: { oldest: ago, newest: ago - days + 1 },
  };
}

function compare(sides: Sides | UnknownReason, count: (span: Span) => number | null): Figure {
  if (typeof sides === 'string') {
    return figure(sides, sides, 0);
  }
  const days = sides.after.oldest - sides.after.newest + 1;
  const perDay = (gained: number | null): Known => (gained === null ? 'incomplete' : gained / days);
  const [before, after] = [count(sides.before), count(sides.after)];
  const value = perDay(after);
  const previous = perDay(before);
  return figure(
    value,
    typeof value === 'string' ? value : typeof previous === 'string' ? previous : [value, previous],
    before ?? 0,
  );
}

function effectOf(event: ModEvent, history: ModHistory, all: readonly ModEvent[], now: Date) {
  const sides = sidesOf(history, agoOf(event.day, now));
  const downloads = downloadsOf([history]);
  const whole =
    typeof sides === 'string' ? null : { oldest: sides.before.oldest, newest: sides.after.newest };
  const coverage = whole && coverageOf([history], whole);
  const isRead = coverage?.known?.oldest === whole?.oldest && coverage?.unreadMods === 0;
  const others = all.filter(({ modUid, kind, day }) => {
    const ago = agoOf(day, now);
    const isNear = whole !== null && ago <= whole.oldest && ago >= whole.newest;
    return isNear && modUid === event.modUid && kind === 'updated';
  });
  return {
    day: event.day,
    mod: history.mod.ref,
    version: event.version,
    days: typeof sides === 'string' ? 0 : sides.after.oldest - sides.after.newest + 1,
    downloads: compare(sides, (span) =>
      isComplete(downloads, span) ? total(downloads, span) : null,
    ),
    endorsements:
      coverage && !isRead
        ? figure('notCovered', 'notCovered', 0)
        : compare(sides, (span) => (coverage ? givenIn(coverage, span).length : null)),
    overlapping: others.length > 1,
  };
}

/** @param shown Events of the period, among `all` of them. */
export function effectsOf(
  shown: readonly ModEvent[],
  all: readonly ModEvent[],
  histories: readonly ModHistory[],
  now: Date,
): UpdateEffect[] {
  return shown
    .filter((event) => event.kind === 'updated')
    .toReversed()
    .slice(0, MAX_UPDATES)
    .flatMap((event) => {
      const history = histories.find(({ mod }) => mod.ref.uid === event.modUid);
      return history ? [effectOf(event, history, all, now)] : [];
    });
}
