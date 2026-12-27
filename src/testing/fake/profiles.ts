// The accounts that the double knows, and those that are followed.

import type { ErrorCode } from '../../app/core/ipc/bindings/ErrorCode';
import type { IpcError } from '../../app/core/ipc/bindings/IpcError';
import type { Profile } from '../../app/core/ipc/bindings/Profile';
import type { SyncStatus } from '../../app/core/ipc/bindings/SyncStatus';
import type { Scenario } from './scenario';
import { OTHER_ACCOUNT_SEEDS } from './second-account';
import {
  beforeFirstSync,
  createOtherWorld,
  createSecondWorld,
  createWorld,
  type FakeWorld,
} from './world';

export const PROFILE_LIMIT = 10;

const FOLLOWED: Partial<Record<Scenario, number>> = {
  onboarding: 0,
  'two-profiles': 2,
  'ten-profiles': PROFILE_LIMIT,
};

const NEVER_SYNCED: SyncStatus = {
  running: false,
  lastSuccessAt: null,
  nextSyncAt: null,
  lastError: null,
};

export interface FakeProfile {
  world: FakeWorld;
  status: SyncStatus;
  /** Its database cannot be opened. */
  readonly unreadable: boolean;
}

// The bridge rejects with a plain IpcError object, so the double does too.
export function fail(code: ErrorCode, message: string): IpcError {
  return { code, message };
}

export class FakeProfiles {
  /** In the order they were added. */
  private readonly followed: FakeProfile[] = [];
  private readonly authors: (() => FakeWorld)[];
  private active: FakeProfile | null = null;

  constructor(scenario: Scenario, now: () => Date, initialStatus: () => SyncStatus) {
    this.authors = [
      () => createWorld(scenario, now()),
      () => createSecondWorld(scenario, now()),
      ...OTHER_ACCOUNT_SEEDS.map((_, index) => () => createOtherWorld(index, scenario, now())),
    ];
    for (const author of this.authors.slice(0, FOLLOWED[scenario] ?? 1)) {
      // The last one of a full list, for this state to be seen.
      const unreadable = this.followed.length === PROFILE_LIMIT - 1;
      this.followed.push({ world: author(), status: initialStatus(), unreadable });
    }
    this.active = this.followed[0] ?? null;
  }

  list(): Profile[] {
    return this.followed.map((profile) => ({
      account: profile.world.account,
      active: profile === this.active,
      unreadActivity: profile.unreadable
        ? null
        : profile.world.activity.filter((item) => !item.read).length,
      sync: profile.status,
    }));
  }

  worlds(): FakeWorld[] {
    return this.followed.map(({ world }) => world);
  }

  /** @param query name of an account, or address of its profile. */
  search(query: string): FakeWorld {
    const name = query
      .trim()
      .replace(/^https?:\/\/(www\.|next\.)?nexusmods\.com\/(profile|users)\//i, '')
      .replace(/[/?#].*$/, '');
    if (!/^[\p{L}\p{N} _.-]{3,}$/u.test(name)) {
      throw fail('invalidInput', `not a username or a profile URL: ${query}`);
    }
    const found = this.authors
      .map((author) => author())
      .find(({ account }) => account.name.toLowerCase() === name.toLowerCase());
    if (!found) {
      throw fail('accountNotFound', `no Nexus Mods account matches '${name}'`);
    }
    return found;
  }

  /** @returns whether it was not followed yet. */
  add(memberId: number): boolean {
    const known = this.find(memberId);
    if (known) {
      this.active = known;
      return false;
    }
    if (this.followed.length >= PROFILE_LIMIT) {
      throw fail('tooManyProfiles', `at most ${PROFILE_LIMIT} profiles can be followed`);
    }
    const world = beforeFirstSync(this.author(memberId));
    this.active = { world, status: NEVER_SYNCED, unreadable: false };
    this.followed.push(this.active);
    return true;
  }

  /** What a first synchronisation finds. */
  author(memberId: number): FakeWorld {
    const found = this.authors
      .map((author) => author())
      .find(({ account }) => account.memberId === memberId);
    if (!found) {
      throw fail('accountNotFound', `no Nexus Mods account has the id ${memberId}`);
    }
    return found;
  }

  activate(memberId: number): void {
    this.active = this.get(memberId);
  }

  remove(memberId: number): void {
    const removed = this.get(memberId);
    this.followed.splice(this.followed.indexOf(removed), 1);
    if (this.active === removed) {
      this.active = this.followed[0] ?? null;
    }
  }

  get(memberId: number): FakeProfile {
    const profile = this.find(memberId);
    if (!profile) {
      throw fail('notTracking', `profile ${memberId} is not followed`);
    }
    return profile;
  }

  find(memberId: number): FakeProfile | undefined {
    return this.followed.find(({ world }) => world.account.memberId === memberId);
  }
}
