// What is known of the invented mods, as the core reads it from its database.

import { addDays, toLocalDay } from '../../../app/core/format/local-day';
import type { AnalyticsScope } from '../../../app/core/ipc/bindings/AnalyticsScope';
import type { DayRange } from '../../../app/core/ipc/bindings/DayRange';
import type { Endorsement } from '../../../app/core/ipc/bindings/Endorsement';
import { ACCOUNT_SEED } from '../catalog';
import { COMPLETED_DAYS, ENDORSEMENT_DAYS } from '../endorsements';
import { between, seededRandom } from '../random';
import type { FakeMod, FakeWorld } from '../world';

/** Every position below is a number of days ago. */
export interface Reading {
  readonly ago: number;
  readonly gain: number;
  /** Previous reading; `null` when the counter was discovered. */
  readonly from: number | null;
}

/** Days during which mods were public; `null` when there is no such limit. */
export interface Life {
  readonly published: number | null;
  readonly removed: number | null;
}

export interface Counter {
  readonly readings: readonly Reading[];
  readonly life: Life;
}

export interface GivenEndorsement {
  readonly at: Date;
  readonly ago: number;
  readonly uid: string;
  readonly member: Endorsement;
}

export interface ModHistory {
  readonly mod: FakeMod;
  readonly readings: readonly Reading[];
  readonly given: readonly GivenEndorsement[];
  /** Oldest day whose endorsements are known; `null` when they all are. */
  readonly endorsedFrom: number | null;
}

export interface AccountHistory {
  readonly uniqueDownloads: Counter;
  readonly kudos: Counter;
  readonly profileViews: Counter;
}

export function agoOf(day: string, now: Date): number {
  const today = Date.parse(`${toLocalDay(now)}T00:00:00Z`);
  return Math.round((today - Date.parse(`${day}T00:00:00Z`)) / 86_400_000);
}

export function dayAt(ago: number, now: Date): string {
  return addDays(toLocalDay(now), -ago);
}

export function rangeAt(
  span: { readonly oldest: number; readonly newest: number } | undefined,
  now: Date,
): DayRange | null {
  return span ? { first: dayAt(span.oldest, now), last: dayAt(span.newest, now) } : null;
}

function inScope(mod: FakeMod, scope: AnalyticsScope): boolean {
  switch (scope.type) {
    case 'all':
      return true;
    case 'game':
      return mod.ref.gameName === scope.name;
    case 'mods':
      return scope.uids.includes(mod.ref.uid);
  }
}

function readingsOf({ seed, downloadGains }: FakeMod, observedDays: number): Reading[] {
  const read = downloadGains.flatMap((gain, ago) => (gain === null ? [] : [{ ago, gain }]));
  const wasThere = seed.age >= observedDays - 1 || seed.oddities?.discovered !== undefined;
  return read.map(({ ago, gain }, index) => ({
    ago,
    gain,
    // Everything a new mod gained dates from its release.
    from: read[index + 1]?.ago ?? (wasThere ? null : seed.age + 1),
  }));
}

function endorsedFrom({ seed }: FakeMod, { scenario }: FakeWorld): number | null {
  const days =
    scenario === 'first-day'
      ? ENDORSEMENT_DAYS
      : seed.oddities?.removed === undefined
        ? COMPLETED_DAYS
        : 60;
  return seed.age < days ? null : days - 1;
}

export function modHistories(world: FakeWorld, scope: AnalyticsScope, now: Date): ModHistory[] {
  return [...world.mods, ...world.removedMods]
    .filter((mod) => inScope(mod, scope))
    .map((mod) => ({
      mod,
      readings: readingsOf(mod, world.observedDays),
      given: [...mod.recentEndorsements, ...mod.olderEndorsements].map((member) => {
        const at = new Date(member.endorsedAt);
        return { at, ago: agoOf(toLocalDay(at), now), uid: mod.ref.uid, member };
      }),
      endorsedFrom: endorsedFrom(mod, world),
    }))
    .sort((left, right) => right.mod.downloads - left.mod.downloads);
}

export function lifeOf(histories: readonly ModHistory[]): Life {
  const removals = histories.flatMap(({ mod }) => mod.seed.oddities?.removed ?? []);
  const allRemoved = removals.length > 0 && removals.length === histories.length;
  return {
    published:
      histories.length === 0 ? null : Math.max(...histories.map(({ mod }) => mod.seed.age)),
    removed: allRemoved ? Math.min(...removals) : null,
  };
}

export function downloadsOf(histories: readonly ModHistory[]): Counter {
  return {
    readings: histories.flatMap((history) => history.readings),
    life: lifeOf(histories),
  };
}

export function accountHistory(world: FakeWorld, now: Date): AccountHistory {
  const random = seededRandom(77);
  const gains = new Map<number, number>();
  for (const { ago, gain } of downloadsOf(modHistories(world, { type: 'all' }, now)).readings) {
    gains.set(ago, (gains.get(ago) ?? 0) + gain);
  }
  const read = [...gains].sort(([left], [right]) => left - right);
  const derive = (gain: (downloads: number) => number, live = 0): Counter => ({
    life: { published: null, removed: null },
    readings: read.map(([ago, downloads], index) => {
      const from = read[index + 1]?.[0] ?? null;
      const gained = from === null ? 0 : gain(downloads);
      return { ago, from, gain: from !== null && ago === 0 ? gained + live : gained };
    }),
  });
  return {
    uniqueDownloads: derive((downloads) => Math.floor(downloads * ACCOUNT_SEED.uniqueShare)),
    kudos: derive(() => (random() < 0.4 ? 1 : 0)),
    profileViews: derive(() => between(random, 12, 70), world.viewsSinceOpened),
  };
}
