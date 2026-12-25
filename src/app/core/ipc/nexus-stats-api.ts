import type { Observable } from 'rxjs';

import type { Account } from './bindings/Account';
import type { ActivityFilter } from './bindings/ActivityFilter';
import type { ActivityPage } from './bindings/ActivityPage';
import type { AlertRule } from './bindings/AlertRule';
import type { AlertRuleDraft } from './bindings/AlertRuleDraft';
import type { Analytics } from './bindings/Analytics';
import type { AnalyticsQuery } from './bindings/AnalyticsQuery';
import type { Bootstrap } from './bindings/Bootstrap';
import type { DailySummary } from './bindings/DailySummary';
import type { Dashboard } from './bindings/Dashboard';
import type { ModDetail } from './bindings/ModDetail';
import type { ModOverview } from './bindings/ModOverview';
import type { Settings } from './bindings/Settings';
import type { SyncReport } from './bindings/SyncReport';
import type { SyncStatus } from './bindings/SyncStatus';

/**
 * Only door between the UI and the Rust core. Every method rejects with an `IpcError`.
 *
 * Components depend on this class and never on Tauri, so the UI runs unchanged on desktop, on
 * mobile, and in a browser against the development double.
 */
export abstract class NexusStatsApi {
  /** Emits whenever a synchronisation starts, succeeds or fails. */
  abstract readonly syncStatus$: Observable<SyncStatus>;
  /** Emits when stored statistics, activity or alerts changed and views must reload. */
  abstract readonly dataChanged$: Observable<void>;

  abstract bootstrap(): Promise<Bootstrap>;

  /** Looks up an account from a username or a profile URL, without tracking it. */
  abstract findAccount(query: string): Promise<Account>;
  /** Starts tracking an account and runs its first synchronisation. */
  abstract trackAccount(memberId: number): Promise<Account>;
  /** Stops tracking and erases every stored statistic, activity and alert rule. */
  abstract untrackAccount(): Promise<void>;

  abstract dashboard(): Promise<Dashboard>;
  /** @param day `YYYY-MM-DD`, local calendar. */
  abstract dailySummary(day: string): Promise<DailySummary>;
  abstract mods(): Promise<ModOverview[]>;
  abstract modDetail(uid: string): Promise<ModDetail>;
  /** Figures of a period and of some mods, compared with the period before. */
  abstract analytics(query: AnalyticsQuery): Promise<Analytics>;

  abstract activity(filter: ActivityFilter, cursor: string | null): Promise<ActivityPage>;
  abstract markActivityRead(): Promise<void>;

  abstract alertRules(): Promise<AlertRule[]>;
  /** @param id `null` to create a rule. */
  abstract saveAlertRule(id: number | null, draft: AlertRuleDraft): Promise<AlertRule>;
  abstract deleteAlertRule(id: number): Promise<void>;

  abstract updateSettings(settings: Settings): Promise<Settings>;
  abstract sendTestNotification(): Promise<void>;

  abstract syncNow(): Promise<SyncReport>;

  /** Opens a nexusmods.com or project page in the system browser. */
  abstract openExternal(url: string): Promise<void>;
}
