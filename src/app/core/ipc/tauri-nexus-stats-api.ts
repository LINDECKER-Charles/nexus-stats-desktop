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
import type { DataChanged } from './bindings/DataChanged';
import type { ModDetail } from './bindings/ModDetail';
import type { ModOverview } from './bindings/ModOverview';
import type { ModPostsReading } from './bindings/ModPostsReading';
import type { ModVideos } from './bindings/ModVideos';
import type { Profile } from './bindings/Profile';
import type { Settings } from './bindings/Settings';
import type { SocialAccount } from './bindings/SocialAccount';
import type { SocialAccountDraft } from './bindings/SocialAccountDraft';
import type { SocialOverview } from './bindings/SocialOverview';
import type { SyncReport } from './bindings/SyncReport';
import type { SyncStatusChanged } from './bindings/SyncStatusChanged';
import type { Video } from './bindings/Video';
import type { VideoDraft } from './bindings/VideoDraft';
import type { VideoPreview } from './bindings/VideoPreview';
import type { VideoReading } from './bindings/VideoReading';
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
  override readonly syncStatus$ = fromTauriEvent<SyncStatusChanged>('sync-status-changed');
  override readonly dataChanged$ = fromTauriEvent<DataChanged>('data-changed');

  override bootstrap(): Promise<Bootstrap> {
    return invoke('bootstrap');
  }

  override findAccount(query: string): Promise<Account> {
    return invoke('find_account', { query });
  }

  override profiles(): Promise<Profile[]> {
    return invoke('profiles');
  }

  override addProfile(memberId: number): Promise<Profile[]> {
    return invoke('add_profile', { memberId });
  }

  override activateProfile(memberId: number): Promise<Profile[]> {
    return invoke('activate_profile', { memberId });
  }

  override removeProfile(memberId: number): Promise<Profile[]> {
    return invoke('remove_profile', { memberId });
  }

  override dashboard(memberId: number): Promise<Dashboard> {
    return invoke('dashboard', { memberId });
  }

  override dailySummary(memberId: number, day: string): Promise<DailySummary> {
    return invoke('daily_summary', { memberId, day });
  }

  override mods(memberId: number): Promise<ModOverview[]> {
    return invoke('mods', { memberId });
  }

  override modDetail(memberId: number, uid: string): Promise<ModDetail> {
    return invoke('mod_detail', { memberId, uid });
  }

  override analytics(memberId: number, query: AnalyticsQuery): Promise<Analytics> {
    return invoke('analytics', { memberId, query });
  }

  override activity(
    memberId: number,
    filter: ActivityFilter,
    cursor: string | null,
  ): Promise<ActivityPage> {
    return invoke('activity', { memberId, filter, cursor });
  }

  override markActivityRead(memberId: number): Promise<void> {
    return invoke('mark_activity_read', { memberId });
  }

  override alertRules(memberId: number): Promise<AlertRule[]> {
    return invoke('alert_rules', { memberId });
  }

  override saveAlertRule(
    memberId: number,
    id: number | null,
    draft: AlertRuleDraft,
  ): Promise<AlertRule> {
    return invoke('save_alert_rule', { memberId, id, draft });
  }

  override deleteAlertRule(memberId: number, id: number): Promise<void> {
    return invoke('delete_alert_rule', { memberId, id });
  }

  override socialOverview(memberId: number): Promise<SocialOverview> {
    return invoke('social_overview', { memberId });
  }

  override saveSocialAccount(
    memberId: number,
    id: number | null,
    draft: SocialAccountDraft,
  ): Promise<SocialAccount> {
    return invoke('save_social_account', { memberId, id, draft });
  }

  override deleteSocialAccount(memberId: number, id: number): Promise<void> {
    return invoke('delete_social_account', { memberId, id });
  }

  override recordFollowers(memberId: number, accountId: number, followers: number): Promise<void> {
    return invoke('record_followers', { memberId, accountId, followers });
  }

  override previewVideo(memberId: number, link: string): Promise<VideoPreview> {
    return invoke('preview_video', { memberId, link });
  }

  override saveVideo(memberId: number, id: number | null, draft: VideoDraft): Promise<Video> {
    return invoke('save_video', { memberId, id, draft });
  }

  override deleteVideo(memberId: number, id: number): Promise<void> {
    return invoke('delete_video', { memberId, id });
  }

  override recordVideoStats(memberId: number, readings: VideoReading[]): Promise<void> {
    return invoke('record_video_stats', { memberId, readings });
  }

  override modVideos(memberId: number, modUid: string): Promise<ModVideos> {
    return invoke('mod_videos', { memberId, modUid });
  }

  override recordModPosts(memberId: number, readings: ModPostsReading[]): Promise<void> {
    return invoke('record_mod_posts', { memberId, readings });
  }

  override updateSettings(settings: Settings): Promise<Settings> {
    return invoke('update_settings', { settings });
  }

  override sendTestNotification(): Promise<void> {
    return invoke('send_test_notification');
  }

  override syncNow(memberId: number): Promise<SyncReport> {
    return invoke('sync_now', { memberId });
  }

  override openExternal(url: string): Promise<void> {
    return openUrl(url);
  }
}
