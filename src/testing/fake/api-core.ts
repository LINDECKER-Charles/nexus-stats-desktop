import { Subject } from 'rxjs';

import type { DataChanged } from '../../app/core/ipc/bindings/DataChanged';
import type { IpcError } from '../../app/core/ipc/bindings/IpcError';
import type { SyncStatusChanged } from '../../app/core/ipc/bindings/SyncStatusChanged';
import { type CloudStatus, NexusStatsApi } from '../../app/core/ipc/nexus-stats-api';
import { fail } from './profiles';
import type { Scenario } from './scenario';
import type { FakeWorld } from './world';

export interface FakeOptions {
  readonly scenario?: Scenario;
  /** Milliseconds added to every call; a synchronisation takes five times as long. */
  readonly latency?: number;
  readonly now?: () => Date;
  /** Milliseconds before the user agrees to connect a platform. Some seconds in a browser. */
  readonly consent?: number;
}

/** What every command of the double relies on: time, scenario, answers and events. */
export abstract class FakeApiCore extends NexusStatsApi {
  protected readonly statuses = new Subject<SyncStatusChanged>();
  protected readonly changes = new Subject<DataChanged>();
  protected readonly scenario: Scenario;
  protected readonly latency: number;
  protected readonly now: () => Date;

  override readonly previewCloud = true;
  private readonly showUpdate = new URLSearchParams(location.search).get('update') === 'demo';
  override readonly cloudChanged$ = new Subject<void>();
  private readonly demoRole = new URLSearchParams(location.search).get('cloud');
  private pairedStatus(mode: string): CloudStatus {
    return {
      account: { email: 'demo@example.org', devices: 2, totp: true, admin: true },
      videos: mode === 'error' ? 'error' : mode === 'syncing' ? 'syncing' : 'synced',
      tracking: 'synced',
      social: mode === 'local' ? 'local' : 'shared',
      role: mode === 'offline' ? 'offline' : 'leader',
      lastSyncAt: this.now().toISOString(),
    };
  }
  cloud: CloudStatus = {
    account: null,
    videos: 'local',
    tracking: 'local',
    social: 'local',
    role: 'standalone',
    lastSyncAt: null,
  };
  override updateCheck(): Promise<string | null> {
    return Promise.resolve(this.showUpdate ? '1.2.3' : null);
  }
  override updateInstall(): Promise<void> {
    return Promise.reject(new Error('Preview'));
  }
  override cloudStatus(): Promise<CloudStatus> {
    return Promise.resolve(this.cloud);
  }
  override cloudPortal(): Promise<void> {
    return this.answer(() => this.requireNetwork());
  }
  override async cloudPair(code: string): Promise<void> {
    await this.wait(this.latency);
    this.requireNetwork();
    if (!code.trim()) throw fail('network', 'invalid');
    this.cloud = {
      ...this.pairedStatus(code),
      social: code === 'local' ? 'local' : code === 'error' ? 'error' : 'shared',
      role: 'leader',
      lastSyncAt: this.now().toISOString(),
    };
    this.cloudChanged$.next();
  }
  override async cloudDisconnect(): Promise<void> {
    await this.wait(this.latency);
    this.cloud = {
      account: null,
      videos: 'local',
      tracking: 'local',
      social: 'local',
      role: 'standalone',
      lastSyncAt: null,
    };
  }
  override readonly syncStatus$ = this.statuses.asObservable();
  override readonly dataChanged$ = this.changes.asObservable();

  constructor({ scenario = 'default', latency = 150, now = () => new Date() }: FakeOptions = {}) {
    super();
    this.scenario = scenario;
    this.latency = latency;
    this.now = now;
    if (this.demoRole) this.cloud = this.pairedStatus(this.demoRole);
  }

  /** Statistics of a profile. */
  protected abstract read<T>(memberId: number, produce: (world: FakeWorld) => T): Promise<T>;

  /** The same, for what changes them. */
  protected write<T>(memberId: number, change: (world: FakeWorld) => T): Promise<T> {
    return this.read(memberId, (world) => {
      const result = change(world);
      this.changes.next({ memberId });
      return result;
    });
  }

  protected syncFailure(): IpcError | null {
    if (this.scenario === 'offline') {
      return fail('network', 'network error: the host could not be resolved');
    }
    return this.scenario === 'error'
      ? fail('nexusUnavailable', 'Nexus Mods answered with an error: 503')
      : null;
  }

  protected requireNetwork(): void {
    const error = this.syncFailure();
    if (error) {
      throw error;
    }
  }

  protected wait(milliseconds: number): Promise<void> {
    return new Promise((resolve) => setTimeout(resolve, milliseconds));
  }

  protected async answer<T>(produce: () => T): Promise<T> {
    await this.wait(this.latency);
    // A copy, as over IPC: the UI never shares objects with the core.
    return structuredClone(produce());
  }
}
