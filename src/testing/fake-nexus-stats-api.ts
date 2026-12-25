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
import type { ErrorCode } from '../app/core/ipc/bindings/ErrorCode';
import type { IpcError } from '../app/core/ipc/bindings/IpcError';
import type { ModDetail } from '../app/core/ipc/bindings/ModDetail';
import type { ModOverview } from '../app/core/ipc/bindings/ModOverview';
import type { Settings } from '../app/core/ipc/bindings/Settings';
import type { SyncReport } from '../app/core/ipc/bindings/SyncReport';
import type { SyncStatus } from '../app/core/ipc/bindings/SyncStatus';
import { NexusStatsApi } from '../app/core/ipc/nexus-stats-api';
import { analytics } from './fake/analytics/analytics';
import * as queries from './fake/queries';
import { seededRandom } from './fake/random';
import type { Scenario } from './fake/scenario';
import { simulateSync } from './fake/simulation';
import { createWorld, type FakeWorld } from './fake/world';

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

// The bridge rejects with a plain IpcError object, so the double does too.
function fail(code: ErrorCode, message: string): IpcError {
  return { code, message };
}

/** In-memory `NexusStatsApi` with synthetic data, for the browser and the tests. */
export class FakeNexusStatsApi extends NexusStatsApi {
  private readonly statuses = new Subject<SyncStatus>();
  private readonly changes = new Subject<void>();
  private readonly scenario: Scenario;
  private readonly latency: number;
  private readonly now: () => Date;
  private readonly random = seededRandom(7);
  private readonly world: FakeWorld;
  private settings = DEFAULT_SETTINGS;
  private tracking: boolean;
  private status: SyncStatus;

  override readonly syncStatus$ = this.statuses.asObservable();
  override readonly dataChanged$ = this.changes.asObservable();

  constructor({ scenario = 'default', latency = 150, now = () => new Date() }: FakeOptions = {}) {
    super();
    this.scenario = scenario;
    this.latency = latency;
    this.now = now;
    this.world = createWorld(scenario, now());
    this.tracking = scenario !== 'onboarding';
    this.status = this.initialStatus();
  }

  override bootstrap(): Promise<Bootstrap> {
    return this.answer(() => ({
      appVersion: '0.1.0-dev',
      formFactor: 'desktop',
      account: this.tracking ? this.world.account : null,
      settings: this.settings,
      sync: this.status,
    }));
  }

  override findAccount(query: string): Promise<Account> {
    return this.answer(() => {
      this.requireNetwork();
      const name = query
        .trim()
        .replace(/^https?:\/\/(www\.|next\.)?nexusmods\.com\/(profile|users)\//i, '')
        .replace(/[/?#].*$/, '');
      if (!/^[\p{L}\p{N} _.-]{3,}$/u.test(name)) {
        throw fail('invalidInput', `not a username or a profile URL: ${query}`);
      }
      if (/unknown|nobody/i.test(name)) {
        throw fail('accountNotFound', `no Nexus Mods account matches '${name}'`);
      }
      return this.world.account;
    });
  }

  override async trackAccount(memberId: number): Promise<Account> {
    await this.answer(() => {
      this.requireNetwork();
      if (memberId !== this.world.account.memberId) {
        throw fail('accountNotFound', `no Nexus Mods account has the id ${memberId}`);
      }
      this.tracking = true;
    });
    await this.syncNow();
    return this.world.account;
  }

  override untrackAccount(): Promise<void> {
    return this.answer(() => {
      this.tracking = false;
      this.changes.next();
    });
  }

  override dashboard(): Promise<Dashboard> {
    return this.read(() => queries.dashboard(this.world, this.now()));
  }

  override dailySummary(day: string): Promise<DailySummary> {
    return this.read(() => queries.dailySummary(this.world, day, this.now()));
  }

  override mods(): Promise<ModOverview[]> {
    return this.read(() => queries.modOverviews(this.world, this.now()));
  }

  override modDetail(uid: string): Promise<ModDetail> {
    return this.read(() => {
      const detail = queries.modDetail(this.world, uid, this.now());
      if (!detail) {
        throw fail('modNotFound', `mod ${uid} is not tracked`);
      }
      return detail;
    });
  }

  override analytics(query: AnalyticsQuery): Promise<Analytics> {
    return this.read(() => analytics(this.world, query, this.now()));
  }

  override activity(filter: ActivityFilter, cursor: string | null): Promise<ActivityPage> {
    return this.read(() => queries.activityPage(this.world, filter, cursor));
  }

  override markActivityRead(): Promise<void> {
    return this.read(() => {
      this.world.activity.forEach((item, index) => {
        this.world.activity[index] = { ...item, read: true };
      });
      this.changes.next();
    });
  }

  override alertRules(): Promise<AlertRule[]> {
    return this.read(() => this.world.rules);
  }

  override saveAlertRule(id: number | null, draft: AlertRuleDraft): Promise<AlertRule> {
    return this.read(() => {
      const rule: AlertRule = {
        id: id ?? Math.max(0, ...this.world.rules.map((existing) => existing.id)) + 1,
        mod: this.world.mods.find((mod) => mod.ref.uid === draft.modUid)?.ref ?? null,
        trigger: draft.trigger,
        enabled: draft.enabled,
      };
      this.world.rules =
        id === null
          ? [...this.world.rules, rule]
          : this.world.rules.map((existing) => (existing.id === id ? rule : existing));
      return rule;
    });
  }

  override deleteAlertRule(id: number): Promise<void> {
    return this.read(() => {
      this.world.rules = this.world.rules.filter((rule) => rule.id !== id);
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

  override async syncNow(): Promise<SyncReport> {
    if (this.status.running) {
      throw fail('syncInProgress', 'a synchronisation is already running');
    }
    this.publish({ ...this.status, running: true });
    await this.wait(this.latency * 5);
    const error = this.syncFailure();
    if (error) {
      this.publish({ ...this.status, running: false, lastError: error });
      throw error;
    }
    const report = simulateSync(this.world, this.random, this.now());
    this.publish(this.successStatus());
    this.changes.next();
    return report;
  }

  override openExternal(url: string): Promise<void> {
    window.open(url, '_blank', 'noopener');
    return Promise.resolve();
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

  private publish(status: SyncStatus): void {
    this.status = status;
    this.statuses.next(status);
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

  /** Statistics of the tracked account. */
  private read<T>(produce: () => T): Promise<T> {
    return this.answer(() => {
      if (this.scenario === 'error') {
        throw fail('storage', 'storage error: the database is locked');
      }
      if (!this.tracking) {
        throw fail('notTracking', 'no account is being tracked');
      }
      return produce();
    });
  }
}
