import { toLocalDay } from '../../app/core/format/local-day';
import type { Account } from '../../app/core/ipc/bindings/Account';
import type { ActivityItem } from '../../app/core/ipc/bindings/ActivityItem';
import type { ActivityKind } from '../../app/core/ipc/bindings/ActivityKind';
import type { AlertRule } from '../../app/core/ipc/bindings/AlertRule';
import type { Endorsement } from '../../app/core/ipc/bindings/Endorsement';
import type { ModRef } from '../../app/core/ipc/bindings/ModRef';
import type { MonthPoint } from '../../app/core/ipc/bindings/MonthPoint';
import { avatar, thumbnail } from './artwork';
import { ACCOUNT_SEED, MEMBER_NAMES, MOD_SEEDS, type ModSeed } from './catalog';
import { between, pick, seededRandom } from './random';
import type { Scenario } from './scenario';

export const HISTORY_DAYS = 90;
/** Days covered by the endorsement history loaded by the first synchronisation. */
export const ENDORSEMENT_DAYS = 30;
const SEED = 20_240_601;
/** Days ago on which the application was not running. */
const UNOBSERVED_DAYS: readonly number[] = [9, 10, 23, 47];

export interface FakeMod {
  readonly ref: ModRef;
  readonly seed: ModSeed;
  readonly createdAt: string;
  readonly updatedAt: string;
  downloads: number;
  endorsements: number;
  /** Indexed by days ago; `null` when not observed. */
  readonly downloadGains: (number | null)[];
  /** Most recent first. */
  readonly recentEndorsements: Endorsement[];
}

export interface FakeWorld {
  readonly account: Account;
  readonly mods: FakeMod[];
  /** Most recent first. */
  readonly activity: ActivityItem[];
  rules: AlertRule[];
  readonly monthly: MonthPoint[];
  /** Days of download history, today included. */
  readonly observedDays: number;
}

export function daysAgo(now: Date, days: number, hours = 0): Date {
  const date = new Date(now);
  date.setDate(date.getDate() - days);
  date.setHours(date.getHours() - hours);
  return date;
}

export function profileUrl(name: string): string {
  return `https://www.nexusmods.com/profile/${name}`;
}

export function fakeAccount(publicModCount: number): Account {
  return {
    memberId: ACCOUNT_SEED.memberId,
    name: ACCOUNT_SEED.name,
    avatarUrl: avatar(ACCOUNT_SEED.name, 28),
    profileUrl: profileUrl(ACCOUNT_SEED.name),
    publicModCount,
    uniqueDownloads: publicModCount === 0 ? 0 : ACCOUNT_SEED.uniqueDownloads,
    kudos: publicModCount === 0 ? 0 : ACCOUNT_SEED.kudos,
    profileViews: ACCOUNT_SEED.profileViews,
  };
}

export function fakeEndorsement(random: () => number, endorsedAt: Date): Endorsement {
  const index = between(random, 0, MEMBER_NAMES.length - 1);
  const name = MEMBER_NAMES[index] ?? pick(random, MEMBER_NAMES);
  return {
    memberId: 500_000 + index,
    memberName: name,
    memberAvatarUrl: index % 4 === 0 ? null : avatar(name, (index * 47) % 360),
    memberProfileUrl: profileUrl(name),
    endorsedAt: endorsedAt.toISOString(),
  };
}

export function endorsementActivity(endorsement: Endorsement): ActivityKind {
  return {
    type: 'endorsement',
    memberName: endorsement.memberName,
    memberAvatarUrl: endorsement.memberAvatarUrl,
    memberProfileUrl: endorsement.memberProfileUrl,
  };
}

function gains(random: () => number, seed: ModSeed, observedDays: number): (number | null)[] {
  const result: (number | null)[] = [];
  let carried = 0;
  // Oldest first, so that an unobserved day carries its gain to the day the app came back.
  for (let ago = HISTORY_DAYS - 1; ago >= 0; ago--) {
    const gain = between(random, Math.round(seed.pace * 0.4), Math.round(seed.pace * 1.6));
    if (ago >= observedDays || ago > seed.age) {
      result[ago] = null;
    } else if (UNOBSERVED_DAYS.includes(ago)) {
      carried += gain;
      result[ago] = null;
    } else {
      // The very first observation has nothing to be compared with.
      result[ago] = ago === observedDays - 1 ? 0 : gain + carried;
      carried = 0;
    }
  }
  return result;
}

function endorsementsOf(random: () => number, seed: ModSeed, now: Date): Endorsement[] {
  const result: Endorsement[] = [];
  const midnight = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  const elapsedToday = now.getTime() - midnight.getTime();
  for (let ago = 0; ago < Math.min(ENDORSEMENT_DAYS, seed.age); ago++) {
    const count = random() < seed.appeal ? between(random, 1, seed.pace > 100 ? 4 : 2) : 0;
    for (let index = 0; index < count; index++) {
      const at = daysAgo(midnight, ago);
      // Today's endorsements must not be in the future.
      at.setTime(at.getTime() + random() * (ago === 0 ? elapsedToday : 86_000_000));
      result.push(fakeEndorsement(random, at));
    }
  }
  return result.sort((left, right) => right.endorsedAt.localeCompare(left.endorsedAt));
}

function fakeMod(
  random: () => number,
  seed: ModSeed,
  index: number,
  now: Date,
  observedDays: number,
): FakeMod {
  const uid = `${(7_000_000_000_000 + index * 4_294_967_296).toFixed(0)}00${index}`;
  const recentEndorsements = endorsementsOf(random, seed, now);
  return {
    ref: {
      uid,
      name: seed.name,
      gameName: seed.game,
      url: `https://www.nexusmods.com/example-game/mods/${100 + index}`,
      thumbnailUrl: index === 6 ? null : thumbnail(seed.name, (index * 67 + 12) % 360),
      adultContent: seed.adult ?? false,
    },
    seed,
    createdAt: daysAgo(now, seed.age, 3).toISOString(),
    updatedAt: daysAgo(now, Math.min(seed.age, between(random, 1, 60)), 5).toISOString(),
    downloads: seed.downloads,
    endorsements: recentEndorsements.length + Math.round(seed.downloads * 0.011),
    downloadGains: gains(random, seed, observedDays),
    recentEndorsements,
  };
}

function initialActivity(mods: readonly FakeMod[], now: Date): ActivityItem[] {
  const entries: Omit<ActivityItem, 'id' | 'read'>[] = mods.flatMap((mod) =>
    mod.recentEndorsements.slice(0, 8).map((endorsement) => ({
      occurredAt: endorsement.endorsedAt,
      mod: mod.ref,
      kind: endorsementActivity(endorsement),
    })),
  );
  const [first, second, third, fourth] = mods;
  const event = (mod: FakeMod | undefined, ago: number, kind: ActivityKind): void => {
    if (mod) {
      entries.push({ occurredAt: daysAgo(now, ago, 1).toISOString(), mod: mod.ref, kind });
    }
  };
  event(fourth, 12, { type: 'modPublished' });
  event(first, 2, { type: 'modUpdated', version: '2.4.1' });
  event(third, 6, { type: 'modUpdated', version: '3.0.0' });
  event(first, 0, {
    type: 'alertTriggered',
    trigger: { type: 'milestone', metric: 'downloads' },
    value: 100_000,
    since: null,
  });
  event(second, 1, {
    type: 'alertTriggered',
    trigger: { type: 'dailyGain', metric: 'downloads', threshold: 50 },
    value: 74,
    since: null,
  });
  event(third, 8, {
    type: 'alertTriggered',
    trigger: { type: 'totalReached', metric: 'endorsements', value: 500 },
    value: 500,
    since: toLocalDay(daysAgo(now, 11)),
  });
  return entries
    .sort((left, right) => left.occurredAt.localeCompare(right.occurredAt))
    .map((entry, index, all) => ({ ...entry, id: index + 1, read: index < all.length - 5 }))
    .reverse();
}

function defaultRules(mods: readonly FakeMod[]): AlertRule[] {
  const rules: AlertRule[] = [
    { id: 1, mod: null, trigger: { type: 'newEndorsement' }, enabled: true },
    { id: 2, mod: null, trigger: { type: 'milestone', metric: 'downloads' }, enabled: true },
    { id: 3, mod: null, trigger: { type: 'milestone', metric: 'endorsements' }, enabled: true },
  ];
  const [first] = mods;
  if (first) {
    const trigger = { type: 'dailyGain', metric: 'downloads', threshold: 300 } as const;
    rules.push({ id: 4, mod: first.ref, trigger, enabled: false });
  }
  return rules;
}

function monthly(random: () => number, now: Date): MonthPoint[] {
  return Array.from({ length: 12 }, (_, index) => {
    const date = new Date(now.getFullYear(), now.getMonth() - (11 - index), 1);
    const downloads = 14_000 + index * 1_500 + between(random, 0, 4_000);
    return {
      year: date.getFullYear(),
      month: date.getMonth() + 1,
      downloads,
      uniqueDownloads: Math.round(downloads * 0.62),
    };
  });
}

export function createWorld(scenario: Scenario, now: Date): FakeWorld {
  const random = seededRandom(SEED);
  const observedDays = scenario === 'first-day' ? 1 : HISTORY_DAYS;
  const seeds = scenario === 'empty' ? [] : MOD_SEEDS;
  const mods = seeds.map((seed, index) => fakeMod(random, seed, index, now, observedDays));
  return {
    account: fakeAccount(mods.length),
    mods,
    activity: scenario === 'first-day' ? [] : initialActivity(mods, now),
    rules: defaultRules(mods),
    monthly: mods.length === 0 ? [] : monthly(random, now),
    observedDays,
  };
}
