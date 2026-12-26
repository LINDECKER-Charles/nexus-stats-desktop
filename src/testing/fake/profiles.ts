// The accounts that the double knows, and those that are followed.

import type { ErrorCode } from '../../app/core/ipc/bindings/ErrorCode';
import type { IpcError } from '../../app/core/ipc/bindings/IpcError';
import type { Profile } from '../../app/core/ipc/bindings/Profile';
import type { SyncStatus } from '../../app/core/ipc/bindings/SyncStatus';
import type { Scenario } from './scenario';
import { createSecondWorld, createWorld, type FakeWorld } from './world';

export const PROFILE_LIMIT = 10;

export interface FakeProfile {
  readonly world: FakeWorld;
  status: SyncStatus;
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

  constructor(
    scenario: Scenario,
    now: () => Date,
    private readonly initialStatus: () => SyncStatus,
  ) {
    this.authors = [() => createWorld(scenario, now()), () => createSecondWorld(scenario, now())];
    const followed = { onboarding: 0, 'two-profiles': 2 }[scenario as string] ?? 1;
    for (const author of this.authors.slice(0, followed)) {
      this.followed.push({ world: author(), status: initialStatus() });
    }
    this.active = this.followed[0] ?? null;
  }

  list(): Profile[] {
    return this.followed.map((profile) => ({
      account: profile.world.account,
      active: profile === this.active,
      unreadActivity: profile.world.activity.filter((item) => !item.read).length,
      sync: profile.status,
    }));
  }

  /** By name when it is one of the two; any other name gives one that can still be added. */
  search(name: string): FakeWorld {
    const worlds = this.authors.map((author) => author());
    const found =
      worlds.find(({ account }) => account.name.toLowerCase() === name.toLowerCase()) ??
      worlds.find(({ account }) => !this.find(account.memberId)) ??
      worlds[0];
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
    const world = this.authors
      .map((author) => author())
      .find(({ account }) => account.memberId === memberId);
    if (!world) {
      throw fail('accountNotFound', `no Nexus Mods account has the id ${memberId}`);
    }
    this.active = { world, status: this.initialStatus() };
    this.followed.push(this.active);
    return true;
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
