import { Injectable } from '@angular/core';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { openUrl } from '@tauri-apps/plugin-opener';
import { Observable, share } from 'rxjs';

import type { AccessGrant } from './bindings/AccessGrant';
import type { Account } from './bindings/Account';
import type { ActivityFilter } from './bindings/ActivityFilter';
import type { ActivityPage } from './bindings/ActivityPage';
import type { AlertRule } from './bindings/AlertRule';
import type { AlertRuleDraft } from './bindings/AlertRuleDraft';
import type { Analytics } from './bindings/Analytics';
import type { AnalyticsQuery } from './bindings/AnalyticsQuery';
import type { Bootstrap } from './bindings/Bootstrap';
import type { Channel } from './bindings/Channel';
import type { DailySummary } from './bindings/DailySummary';
import type { Dashboard } from './bindings/Dashboard';
import type { DataChanged } from './bindings/DataChanged';
import type { ModDetail } from './bindings/ModDetail';
import type { ModOverview } from './bindings/ModOverview';
import type { ModPostsReading } from './bindings/ModPostsReading';
import type { ModVideos } from './bindings/ModVideos';
import type { Platform } from './bindings/Platform';
import type { PlatformAccess } from './bindings/PlatformAccess';
import type { Profile } from './bindings/Profile';
import type { Settings } from './bindings/Settings';
import type { SyncReport } from './bindings/SyncReport';
import type { SyncStatusChanged } from './bindings/SyncStatusChanged';
import type { Video } from './bindings/Video';
import type { VideoHistory } from './bindings/VideoHistory';
import type { VideoLink } from './bindings/VideoLink';
import type { VideosOverview } from './bindings/VideosOverview';
import { type CloudStatus, NexusStatsApi } from './nexus-stats-api';

function fromTauriEvent<T>(name: string): Observable<T> {
  return new Observable<T>((subscriber) => {
    const unlisten = listen<T>(name, ({ payload }) => subscriber.next(payload));
    unlisten.catch((error: unknown) => subscriber.error(error));
    return () => void unlisten.then((stop) => stop());
  }).pipe(share());
}

@Injectable()
export class TauriNexusStatsApi extends NexusStatsApi {
  override readonly cloudChanged$ = fromTauriEvent<void>('cloud-changed');
  override updateCheck(): Promise<string | null> {
    return invoke('update_check');
  }
  override updateInstall(version: string): Promise<void> {
    return invoke('update_install', { version });
  }
  override cloudStatus(): Promise<CloudStatus> {
    return invoke('cloud_status');
  }
  override cloudPortal(): Promise<void> {
    return invoke('cloud_portal');
  }
  override cloudPair(code: string): Promise<void> {
    return invoke('cloud_pair', { code });
  }
  override cloudDisconnect(): Promise<void> {
    return invoke('cloud_disconnect');
  }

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

  override videos(memberId: number): Promise<VideosOverview> {
    return invoke('videos', { memberId });
  }

  override videoLibrary(memberId: number): Promise<Video[]> {
    return invoke('video_library', { memberId });
  }

  override followVideos(memberId: number, links: VideoLink[]): Promise<void> {
    return invoke('follow_videos', { memberId, links });
  }

  override unfollowVideos(memberId: number, videoIds: number[]): Promise<void> {
    return invoke('unfollow_videos', { memberId, videoIds });
  }

  override videoHistory(memberId: number, videoId: number): Promise<VideoHistory> {
    return invoke('video_history', { memberId, videoId });
  }

  override modVideos(memberId: number, modUid: string): Promise<ModVideos> {
    return invoke('mod_videos', { memberId, modUid });
  }

  override readVideos(memberId: number): Promise<void> {
    return invoke('read_videos', { memberId });
  }

  override platformAccess(): Promise<PlatformAccess[]> {
    return invoke('platform_access');
  }

  override connectPlatform(
    memberId: number,
    platform: Platform,
    grant: AccessGrant,
  ): Promise<Channel> {
    return invoke('connect_platform', { memberId, platform, grant });
  }

  override cancelConnection(): Promise<void> {
    return invoke('cancel_connection');
  }

  override disconnectPlatform(memberId: number, platform: Platform): Promise<void> {
    return invoke('disconnect_platform', { memberId, platform });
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
