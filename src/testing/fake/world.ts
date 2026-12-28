import { toLocalDay } from '../../app/core/format/local-day';
import type { Account } from '../../app/core/ipc/bindings/Account';
import type { ActivityItem } from '../../app/core/ipc/bindings/ActivityItem';
import type { ActivityKind } from '../../app/core/ipc/bindings/ActivityKind';
import type { AlertRule } from '../../app/core/ipc/bindings/AlertRule';
import type { Endorsement } from '../../app/core/ipc/bindings/Endorsement';
import type { ModRef } from '../../app/core/ipc/bindings/ModRef';
import { avatar, profileUrl, thumbnail } from './artwork';
import { ACCOUNT_SEED, type AccountSeed, MOD_SEEDS, type ModSeed } from './catalog';
import { EDGE_CASE_SEEDS } from './edge-cases';
import { olderEndorsements, recentEndorsements, unknownEndorsements } from './endorsements';
import { dailyGains, observedGains, UNOBSERVED_DAYS, UNOBSERVED_LATELY } from './gains';
import { between, seededRandom } from './random';
import type { Scenario } from './scenario';
import { OTHER_ACCOUNT_SEEDS, SECOND_ACCOUNT_SEED, SECOND_MOD_SEEDS } from './second-account';
import { type ActivityEntry, videoAlerts } from './social/events';
import { sampleSocial } from './social/samples';
import { emptySocial, type SocialState } from './social/state';

/** Days followed by the application, today included. */
const TRACKED_DAYS = 220;
const SEED = 20_240_601;

export interface FakeMod {
  readonly ref: ModRef;
  readonly seed: ModSeed;
  readonly createdAt: string;
  readonly updatedAt: string;
  downloads: number;
  endorsements: number;
  /** What it gained every day since its release, by days ago. Adds up to `downloads`. */
  readonly dailyGains: number[];
  /** What the application read, by days ago; `null` when it did not. */
  readonly downloadGains: (number | null)[];
  /** Those of the last thirty days, most recent first. */
  readonly recentEndorsements: Endorsement[];
  readonly olderEndorsements: Endorsement[];
}

export interface FakeWorld {
  readonly account: Account;
  /** The public ones. */
  readonly mods: FakeMod[];
  /** Those that left the public list. */
  readonly removedMods: FakeMod[];
  /** Most recent first. */
  readonly activity: ActivityItem[];
  rules: AlertRule[];
  /** Channels, videos and posts. */
  readonly social: SocialState;
  /** Days of download history, today included. */
  readonly observedDays: number;
  /** Profile views found by the synchronisations of this session. */
  viewsSinceOpened: number;
  readonly scenario: Scenario;
}

export function daysAgo(now: Date, days: number, hours = 0): Date {
  const date = new Date(now);
  date.setDate(date.getDate() - days);
  date.setHours(date.getHours() - hours);
  return date;
}

function fakeAccount(seed: AccountSeed, publicModCount: number, downloads: number): Account {
  return {
    memberId: seed.memberId,
    name: seed.name,
    ...(seed === ACCOUNT_SEED && { nexusStatus: 'banned' as const }),
    ...(seed === SECOND_ACCOUNT_SEED && { nexusStatus: 'notBanned' as const }),
    avatarUrl: avatar(seed.name, seed.memberId === ACCOUNT_SEED.memberId ? 28 : 205),
    profileUrl: profileUrl(seed.name),
    publicModCount,
    uniqueDownloads: Math.round(downloads * seed.uniqueShare),
    kudos: publicModCount === 0 ? 0 : seed.kudos,
    profileViews: seed.profileViews,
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

function fakeMod(
  random: () => number,
  seed: ModSeed,
  index: number,
  now: Date,
  observedDays: number,
  unobserved: readonly number[],
): FakeMod {
  const uid = `${(7_000_000_000_000 + index * 4_294_967_296).toFixed(0)}00${index}`;
  const recent = recentEndorsements(random, seed, now);
  const older = olderEndorsements(seededRandom(900 + index), seed, recent, now);
  const gains = dailyGains(random, seededRandom(1_300 + index), seed);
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
    endorsements: recent.length + older.length + unknownEndorsements(seed),
    dailyGains: gains,
    downloadGains: observedGains(gains, seed, observedDays, unobserved),
    recentEndorsements: recent,
    olderEndorsements: older,
  };
}

function initialActivity(mods: readonly FakeMod[], social: SocialState, now: Date): ActivityItem[] {
  const entries: ActivityEntry[] = mods.flatMap((mod) =>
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
  return [...entries, ...videoAlerts(social, now)]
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

const SEEDS: Partial<Record<Scenario, readonly ModSeed[]>> = {
  empty: [],
  'edge-cases': EDGE_CASE_SEEDS,
};

/** Keeps the uids of the second account apart: a mod has a single author. */
const SECOND_ACCOUNT_INDEX = 40;

export function createWorld(scenario: Scenario, now: Date): FakeWorld {
  const seeds = SEEDS[scenario] ?? MOD_SEEDS;
  return worldOf(ACCOUNT_SEED, seeds, 0, scenario, now);
}

export function createSecondWorld(scenario: Scenario, now: Date): FakeWorld {
  return worldOf(SECOND_ACCOUNT_SEED, SECOND_MOD_SEEDS, SECOND_ACCOUNT_INDEX, scenario, now);
}

/** @param index in `OTHER_ACCOUNT_SEEDS`. */
export function createOtherWorld(index: number, scenario: Scenario, now: Date): FakeWorld {
  const account = OTHER_ACCOUNT_SEEDS[index] ?? SECOND_ACCOUNT_SEED;
  const firstIndex = SECOND_ACCOUNT_INDEX + (index + 1) * SECOND_MOD_SEEDS.length;
  return worldOf(account, SECOND_MOD_SEEDS, firstIndex, scenario, now);
}

/** What is known of an account that was just added: nothing but its public figures. */
export function beforeFirstSync(world: FakeWorld): FakeWorld {
  return {
    ...world,
    mods: [],
    removedMods: [],
    activity: [],
    rules: defaultRules([]),
    social: emptySocial(),
  };
}

function worldOf(
  account: AccountSeed,
  seeds: readonly ModSeed[],
  firstIndex: number,
  scenario: Scenario,
  now: Date,
): FakeWorld {
  const random = seededRandom(SEED + firstIndex);
  const observedDays = scenario === 'first-day' ? 1 : TRACKED_DAYS;
  const unobserved = scenario === 'edge-cases' ? UNOBSERVED_LATELY : UNOBSERVED_DAYS;
  const all = seeds.map((seed, index) =>
    fakeMod(random, seed, firstIndex + index, now, observedDays, unobserved),
  );
  const mods = all.filter((mod) => mod.seed.oddities?.removed === undefined);
  // Nothing is connected nor typed for the others yet.
  const social = account === ACCOUNT_SEED ? sampleSocial(scenario, all, now) : emptySocial();
  const downloads = all.reduce((total, mod) => total + mod.downloads, 0);
  return {
    account: fakeAccount(account, mods.length, downloads),
    mods,
    removedMods: all.filter((mod) => !mods.includes(mod)),
    activity: scenario === 'first-day' ? [] : initialActivity(mods, social, now),
    rules: defaultRules(mods),
    social,
    observedDays,
    viewsSinceOpened: 0,
    scenario,
  };
}
