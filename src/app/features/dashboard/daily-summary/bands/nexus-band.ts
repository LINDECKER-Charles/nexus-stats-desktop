import { mdiDownload, mdiEye, mdiForum, mdiHeart, mdiPuzzle, mdiThumbUp } from '@mdi/js';

import type { DailySummary } from '../../../../core/ipc/bindings/DailySummary';
import { catchUpsOf, compareAccount, compareTotals } from '../day-breakdown';
import type { BandCell, BandNote, SummaryBand } from './band';

const POSTS_ROUTE = '/mods/posts';

/**
 * Gains of the day on Nexus Mods, each next to its change since the day before.
 *
 * @param postsShown whether the posts typed by the user are shown at all.
 */
export function nexusBand(summary: DailySummary, postsShown: boolean): SummaryBand {
  const change = compareTotals(summary);
  const accountChange = compareAccount(summary);
  const accountUnknown = summary.day === summary.firstDay ? 'analytics.unknown.firstReading' : null;
  const { observed, totals, accountGains } = summary;
  return {
    id: 'nexus',
    name: 'Nexus Mods',
    icon: mdiPuzzle,
    detail: observed ? { kind: 'count', key: 'units.activeMods', count: totals.activeMods } : null,
    cells: [
      cell('downloads', 'metrics.downloads', mdiDownload, observed ? totals.downloads : null, {
        delta: change?.downloads,
      }),
      cell('endorsements', 'metrics.endorsements', mdiThumbUp, totals.endorsements, {
        delta: change?.endorsements,
      }),
      cell('kudos', 'metrics.kudos', mdiHeart, accountGains?.kudos ?? null, {
        unknown: accountUnknown,
        delta: accountChange?.kudos,
      }),
      cell('profileViews', 'metrics.profileViews', mdiEye, accountGains?.profileViews ?? null, {
        unknown: accountUnknown,
        delta: accountChange?.profileViews,
      }),
      ...(postsShown ? [postsCell(summary)] : []),
    ],
    captions: [
      { kind: 'text', key: captionOf(summary, change !== null) },
      ...catchUpsOf(summary, postsShown).map(({ key, since }): BandNote => ({
        kind: 'since',
        key,
        day: since,
      })),
    ],
  };
}

function cell(
  id: string,
  label: BandCell['label'],
  icon: string,
  value: number | null,
  extra: Partial<BandCell>,
): BandCell {
  return { id, label, icon, value, unknown: null, notes: [], ...extra };
}

/** Always there, even before a first number: no API gives them, so the user is shown where to type. */
function postsCell({ posts }: DailySummary): BandCell {
  const link = { label: 'summary.typePosts', route: POSTS_ROUTE } as const;
  if (posts === null) {
    return cell('posts', 'metrics.posts', mdiForum, null, { unknown: 'typed.never', link });
  }
  const notes: BandNote[] = [{ kind: 'total', value: posts.total.value ?? 0 }];
  if (posts.total.unknown > 0) {
    notes.push({ kind: 'count', key: 'units.modsWithoutPosts', count: posts.total.unknown });
  }
  return cell('posts', 'metrics.posts', mdiForum, posts.gain?.amount ?? null, {
    unknown: 'summary.postsUnknown',
    notes,
    link,
  });
}

function captionOf({ observed, day, lastDay }: DailySummary, compared: boolean) {
  if (!observed) {
    return day === lastDay ? 'summary.notObservedYet' : 'summary.notObserved';
  }
  return compared ? 'summary.versusPrevious' : 'summary.noPrevious';
}
