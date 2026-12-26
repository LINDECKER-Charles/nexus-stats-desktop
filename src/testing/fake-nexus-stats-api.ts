import { Subject } from 'rxjs';

import type { Account } from '../app/core/ipc/bindings/Account';
import type { ActivityFilter } from '../app/core/ipc/bindings/ActivityFilter';
import type { ActivityPage } from '../app/core/ipc/bindings/ActivityPage';
import type { AlertRule } from '../app/core/ipc/bindings/AlertRule';
import type { AlertRuleDraft } from '../app/core/ipc/bindings/AlertRuleDraft';
import type { Analytics } from '../app/core/ipc/bindings/Analytics';
import type { AnalyticsQuery } from '../app/core/ipc/bindings/AnalyticsQuery';
import type { Bootstrap } from '../app/core/ipc/bindings/Bootstrap';
import type { DailySummary } from '../app/core/ipc/bindings/DailySummary';
import type { Dashboard } from '../app/core/ipc/bindings/Dashboard';
import type { DataChanged } from '../app/core/ipc/bindings/DataChanged';
import type { IpcError } from '../app/core/ipc/bindings/IpcError';
import type { ModDetail } from '../app/core/ipc/bindings/ModDetail';
import type { ModOverview } from '../app/core/ipc/bindings/ModOverview';
import type { Profile } from '../app/core/ipc/bindings/Profile';
import type { Settings } from '../app/core/ipc/bindings/Settings';
import type { SyncReport } from '../app/core/ipc/bindings/SyncReport';
import type { SyncStatus } from '../app/core/ipc/bindings/SyncStatus';
import type { SyncStatusChanged } from '../app/core/ipc/bindings/SyncStatusChanged';
import { NexusStatsApi } from '../app/core/ipc/nexus-stats-api';
import { analytics } from './fake/analytics/analytics';
import { fail, type FakeProfile, FakeProfiles, PROFILE_LIMIT } from './fake/profiles';
import * as queries from './fake/queries';
import { seededRandom } from './fake/random';
import type { Scenario } from './fake/scenario';
import { simulateSync } from './fake/simulation';
import type { FakeWorld } from './fake/world';

export interface FakeOptions {
  readonly scenario?: Scenario;
  /** Milliseconds added to every call; a synchronisation takes five times as long. */
  readonly latency?: number;
  readonly now?: () => Date;
}

const DEFAULT_SETTINGS: Settings = {
  language: 'system',
  syncIntervalMinutes: 30,
  notificationsEnabled: true,
  dailyDigestEnabled: true,
  dailyDigestTime: '20:00',
  launchAtStartup: false,
  closeToTray: true,
};

const DAMAGED = fail('storage', 'storage error: the database is damaged');

/** In-memory `NexusStatsApi` with synthetic data, for the browser and the tests. */
export class FakeNexusStatsApi extends NexusStatsApi {
  private readonly statuses = new Subject<SyncStatusChanged>();
  private readonly changes = new Subject<DataChanged>();
  private readonly scenario: Scenario;
  private readonly latency: number;
  private readonly now: () => Date;
  private readonly random = seededRandom(7);
  private readonly followed: FakeProfiles;
  private settings = DEFAULT_SETTINGS;
  private nextFailure: IpcError | null = null;
  /** Last synchronisation asked for. */
  private syncing: Promise<unknown> = Promise.resolve();

  override readonly syncStatus$ = this.statuses.asObservable();
  override readonly dataChanged$ = this.changes.asObservable();

  constructor({ scenario = 'default', latency = 150, now = () => new Date() }: FakeOptions = {}) {
    super();
    this.scenario = scenario;
    this.latency = latency;
    this.now = now;
    this.followed = new FakeProfiles(scenario, now, () => this.initialStatus());
  }

  override bootstrap(): Promise<Bootstrap> {
    return this.answer(() => ({
      appVersion: '0.1.0-dev',
      formFactor: 'desktop',
      profiles: this.followed.list(),
      profileLimit: PROFILE_LIMIT,
      settings: this.settings,
    }));
  }

  override findAccount(query: string): Promise<Account> {
    return this.answer(() => {
      this.requireNetwork();
      return this.followed.search(query).account;
    });
  }

  override profiles(): Promise<Profile[]> {
    return this.answer(() => this.followed.list());
  }

  override addProfile(memberId: number): Promise<Profile[]> {
    return this.answer(() => {
      this.requireNetwork();
      if (this.followed.add(memberId)) {
        // Goes on after the answer, and may fail without cancelling the addition.
        this.syncNow(memberId).catch(() => undefined);
      }
      return this.followed.list();
    });
  }

  override activateProfile(memberId: number): Promise<Profile[]> {
    return this.answer(() => {
      this.followed.activate(memberId);
      return this.followed.list();
    });
  }

  override removeProfile(memberId: number): Promise<Profile[]> {
    return this.answer(() => {
      this.followed.remove(memberId);
      return this.followed.list();
    });
  }

  override dashboard(memberId: number): Promise<Dashboard> {
    return this.read(memberId, (world) => queries.dashboard(world, this.now()));
  }

  override dailySummary(memberId: number, day: string): Promise<DailySummary> {
    return this.read(memberId, (world) => queries.dailySummary(world, day, this.now()));
  }

  override mods(memberId: number): Promise<ModOverview[]> {
    return this.read(memberId, (world) => queries.modOverviews(world, this.now()));
  }

  override modDetail(memberId: number, uid: string): Promise<ModDetail> {
    return this.read(memberId, (world) => {
      const detail = queries.modDetail(world, uid, this.now());
      if (!detail) {
        throw fail('modNotFound', `mod ${uid} is not tracked`);
      }
      return detail;
    });
  }

  override analytics(memberId: number, query: AnalyticsQuery): Promise<Analytics> {
    return this.read(memberId, (world) => analytics(world, query, this.now()));
  }

  override activity(
    memberId: number,
    filter: ActivityFilter,
    cursor: string | null,
  ): Promise<ActivityPage> {
    return this.read(memberId, (world) => queries.activityPage(world, filter, cursor));
  }

  override markActivityRead(memberId: number): Promise<void> {
    return this.read(memberId, (world) => {
      world.activity.forEach((item, index) => {
        world.activity[index] = { ...item, read: true };
      });
      this.changes.next({ memberId });
    });
  }

  override alertRules(memberId: number): Promise<AlertRule[]> {
    return this.read(memberId, (world) => world.rules);
  }

  override saveAlertRule(
    memberId: number,
    id: number | null,
    draft: AlertRuleDraft,
  ): Promise<AlertRule> {
    return this.read(memberId, (world) => queries.saveRule(world, id, draft));
  }

  override deleteAlertRule(memberId: number, id: number): Promise<void> {
    return this.read(memberId, (world) => {
      world.rules = world.rules.filter((rule) => rule.id !== id);
    });
  }

  override updateSettings(settings: Settings): Promise<Settings> {
    return this.answer(() => {
      const { syncIntervalMinutes: interval } = settings;
      if (interval < 15 || interval > 720) {
        throw fail('invalidInput', `sync interval out of range: ${interval}`);
      }
      this.settings = { ...settings };
      return this.settings;
    });
  }

  override sendTestNotification(): Promise<void> {
    return this.answer(() => undefined);
  }

  override async syncNow(memberId: number): Promise<SyncReport> {
    const profile = this.followed.get(memberId);
    if (profile.status.running) {
      throw fail('syncInProgress', 'a synchronisation is already running');
    }
    // One at a time: the others wait for their turn.
    const turn = this.syncing.then(() => this.synchronise(memberId, profile));
    this.syncing = turn.catch(() => undefined);
    return turn;
  }

  private async synchronise(memberId: number, profile: FakeProfile): Promise<SyncReport> {
    this.publish(profile, { ...profile.status, running: true });
    await this.wait(this.latency * 5);
    if (this.followed.find(memberId) !== profile) {
      throw fail('notTracking', `profile ${memberId} is no longer followed`);
    }
    const error = this.nextFailure ?? this.syncFailure() ?? (profile.unreadable ? DAMAGED : null);
    this.nextFailure = null;
    if (error) {
      this.publish(profile, { ...profile.status, running: false, lastError: error });
      throw error;
    }
    if (profile.status.lastSuccessAt === null) {
      profile.world = this.followed.author(memberId);
    }
    const report = simulateSync(profile.world, this.random, this.now());
    this.publish(profile, this.successStatus());
    this.changes.next({ memberId });
    return report;
  }

  override openExternal(url: string): Promise<void> {
    window.open(url, '_blank', 'noopener');
    return Promise.resolve();
  }

  /** Whatever the scenario, for the tests. */
  failNextSync(error: IpcError): void {
    this.nextFailure = error;
  }

  private initialStatus(): SyncStatus {
    const status = this.successStatus();
    const error = this.syncFailure();
    return error ? { ...status, lastError: error } : status;
  }

  private successStatus(): SyncStatus {
    const now = this.now().getTime();
    return {
      running: false,
      lastSuccessAt: new Date(now).toISOString(),
      nextSyncAt: new Date(now + this.settings.syncIntervalMinutes * 60_000).toISOString(),
      lastError: null,
    };
  }

  private syncFailure(): IpcError | null {
    if (this.scenario === 'offline') {
      return fail('network', 'network error: the host could not be resolved');
    }
    return this.scenario === 'error'
      ? fail('nexusUnavailable', 'Nexus Mods answered with an error: 503')
      : null;
  }

  private publish(profile: FakeProfile, status: SyncStatus): void {
    profile.status = status;
    this.statuses.next({ memberId: profile.world.account.memberId, status });
  }

  private requireNetwork(): void {
    const error = this.syncFailure();
    if (error) {
      throw error;
    }
  }

  private wait(milliseconds: number): Promise<void> {
    return new Promise((resolve) => setTimeout(resolve, milliseconds));
  }

  private async answer<T>(produce: () => T): Promise<T> {
    await this.wait(this.latency);
    // A copy, as over IPC: the UI never shares objects with the core.
    return structuredClone(produce());
  }

  /** Statistics of a profile. */
  private read<T>(memberId: number, produce: (world: FakeWorld) => T): Promise<T> {
    return this.answer(() => {
      if (this.scenario === 'error') {
        throw fail('storage', 'storage error: the database is locked');
      }
      const { unreadable, world } = this.followed.get(memberId);
      if (unreadable) {
        throw DAMAGED;
      }
      return produce(world);
    });
  }
}
