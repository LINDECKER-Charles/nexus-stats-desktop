import { Injectable } from '@angular/core';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { openUrl } from '@tauri-apps/plugin-opener';
import { Observable, share } from 'rxjs';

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
import { NexusStatsApi } from './nexus-stats-api';

function fromTauriEvent<T>(name: string): Observable<T> {
  return new Observable<T>((subscriber) => {
    const unlisten = listen<T>(name, ({ payload }) => subscriber.next(payload));
    unlisten.catch((error: unknown) => subscriber.error(error));
    return () => void unlisten.then((stop) => stop());
  }).pipe(share());
}

@Injectable()
export class TauriNexusStatsApi extends NexusStatsApi {
  override readonly syncStatus$ = fromTauriEvent<SyncStatus>('sync-status-changed');
  override readonly dataChanged$ = fromTauriEvent<void>('data-changed');

  override bootstrap(): Promise<Bootstrap> {
    return invoke('bootstrap');
  }

  override findAccount(query: string): Promise<Account> {
    return invoke('find_account', { query });
  }

  override trackAccount(memberId: number): Promise<Account> {
    return invoke('track_account', { memberId });
  }

  override untrackAccount(): Promise<void> {
    return invoke('untrack_account');
  }

  override dashboard(): Promise<Dashboard> {
    return invoke('dashboard');
  }

  override dailySummary(day: string): Promise<DailySummary> {
    return invoke('daily_summary', { day });
  }

  override mods(): Promise<ModOverview[]> {
    return invoke('mods');
  }

  override modDetail(uid: string): Promise<ModDetail> {
    return invoke('mod_detail', { uid });
  }

  override analytics(query: AnalyticsQuery): Promise<Analytics> {
    return invoke('analytics', { query });
  }

  override activity(filter: ActivityFilter, cursor: string | null): Promise<ActivityPage> {
    return invoke('activity', { filter, cursor });
  }

  override markActivityRead(): Promise<void> {
    return invoke('mark_activity_read');
  }

  override alertRules(): Promise<AlertRule[]> {
    return invoke('alert_rules');
  }

  override saveAlertRule(id: number | null, draft: AlertRuleDraft): Promise<AlertRule> {
    return invoke('save_alert_rule', { id, draft });
  }

  override deleteAlertRule(id: number): Promise<void> {
    return invoke('delete_alert_rule', { id });
  }

  override updateSettings(settings: Settings): Promise<Settings> {
    return invoke('update_settings', { settings });
  }

  override sendTestNotification(): Promise<void> {
    return invoke('send_test_notification');
  }

  override syncNow(): Promise<SyncReport> {
    return invoke('sync_now');
  }

  override openExternal(url: string): Promise<void> {
    return openUrl(url);
  }
}
