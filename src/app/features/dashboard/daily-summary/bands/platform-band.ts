import { mdiAccountMultiple, mdiComment, mdiEye, mdiThumbUp } from '@mdi/js';

import { addDays } from '../../../../core/format/local-day';
import type { CounterOfDay } from '../../../../core/ipc/bindings/CounterOfDay';
import type { CounterReading } from '../../../../core/ipc/bindings/CounterReading';
import type { PlatformDay } from '../../../../core/ipc/bindings/PlatformDay';
import { PLATFORMS } from '../../../../shared/platform/platforms';
import type { BandCell, BandNote, SummaryBand } from './band';

/** Platforms give the gains of a day this many days later, at most. */
const LATE_DAYS = 3;

type Counter = 'views' | 'likes' | 'comments';

const COUNTERS: readonly (readonly [Counter, string])[] = [
  ['views', mdiEye],
  ['likes', mdiThumbUp],
  ['comments', mdiComment],
];

/**
 * Totals of the followed videos as the platform gave them, next to those of the day before. No
 * difference is made: the platforms forbid figures computed from theirs.
 */
export function platformBand(figures: PlatformDay, day: string, today: string): SummaryBand {
  const { platform, videos } = figures;
  const brand = PLATFORMS[platform];
  const band = {
    id: platform,
    name: brand.name,
    icon: brand.icon,
    detail: { kind: 'count', key: 'units.followedVideos', count: videos } as const,
  };
  if (videos === 0) {
    return {
      ...band,
      cells: [],
      captions: [{ kind: 'text', key: 'summary.noVideoFollowed' }],
      link: { label: 'videos.add', route: '/videos/add' },
    };
  }
  const eve = addDays(day, -1);
  const leftOut = COUNTERS.map(([id]) => leftOutOf(figures[id], figures.previousOn));
  // The same videos missing from each counter are said once, for the whole band.
  const shared = leftOut.every((count) => count === leftOut[0]) ? (leftOut[0] ?? 0) : 0;
  const cells = COUNTERS.map(([id, icon], index) =>
    counterCell(id, icon, figures[id], {
      previousOn: figures.previousOn,
      eve,
      leftOut: shared > 0 ? 0 : (leftOut[index] ?? 0),
    }),
  );
  const leftOutCaption: BandNote[] =
    shared > 0 ? [{ kind: 'count', key: 'summary.videosLeftOutBefore', count: shared }] : [];
  return {
    ...band,
    cells: [...cells, followersCell(figures.followers, eve)],
    captions: [...leftOutCaption, ...captionsOf(figures, day, today)],
  };
}

/** Videos in the total but not in the one before: next to it, the difference would pass for a gain. */
function leftOutOf({ total, previous }: CounterOfDay, previousOn: string | null): number {
  return previous?.value != null && previousOn !== null
    ? Math.max(previous.unknown - total.unknown, 0)
    : 0;
}

interface CellContext {
  readonly previousOn: string | null;
  readonly eve: string;
  readonly leftOut: number;
}

function counterCell(
  id: Counter,
  icon: string,
  { total, previous, gained }: CounterOfDay,
  { previousOn, eve, leftOut }: CellContext,
): BandCell {
  const notes: BandNote[] = [];
  if (previous?.value != null && previousOn !== null) {
    notes.push(previousNote(previous.value, previousOn, eve));
  }
  if (leftOut > 0) {
    notes.push({ kind: 'count', key: 'units.videosLeftOutBefore', count: leftOut });
  }
  if (gained !== null) {
    notes.push({ kind: 'gained', value: gained });
  }
  if (total.value !== null && total.unknown > 0) {
    notes.push({ kind: 'count', key: 'units.videosWithoutThisNumber', count: total.unknown });
  }
  return {
    id,
    label: `counters.${id}`,
    icon,
    value: total.value,
    unknown: 'videos.unknownTotal',
    notes,
  };
}

function followersCell(followers: CounterReading | null, eve: string): BandCell {
  const previous = followers?.previous;
  return {
    id: 'followers',
    label: 'counters.followers',
    icon: mdiAccountMultiple,
    value: followers?.value ?? null,
    unknown: 'videos.unknownWhy',
    notes: previous ? [previousNote(previous.value, previous.day, eve)] : [],
  };
}

function previousNote(value: number, day: string, eve: string): BandNote {
  return { kind: 'previous', value, day, eve: day === eve };
}

function captionsOf({ readOn, views }: PlatformDay, day: string, today: string): BandNote[] {
  if (readOn === null) {
    return [{ kind: 'text', key: 'summary.videosNotRead' }];
  }
  if (readOn !== day) {
    return [{ kind: 'since', key: 'summary.videosReadOn', day: readOn }];
  }
  const recent = day >= addDays(today, -LATE_DAYS);
  return views.gained === null && recent ? [{ kind: 'text', key: 'summary.gainsLate' }] : [];
}
