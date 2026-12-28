import type { Observable } from 'rxjs';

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

type TransferState = 'local' | 'syncing' | 'synced' | 'error';
export interface CloudStatus {
  account: { email: string; devices: number; totp: boolean; admin: boolean } | null;
  videos: TransferState;
  tracking: TransferState;
  social: 'local' | 'shared' | 'error';
  role: 'standalone' | 'connecting' | 'leader' | 'follower' | 'server' | 'offline' | 'revoked';
  lastSyncAt: string | null;
}

/**
 * Only door between the UI and the Rust core. Every method rejects with an `IpcError`.
 *
 * Components depend on this class and never on Tauri, so the UI runs unchanged on desktop, on
 * mobile, and in a browser against the development double.
 *
 * Statistics always name their profile, by its Nexus Mods member id: an answer or a change never
 * lands under another profile, even when the user switches meanwhile. A profile that is no longer
 * followed rejects with `notTracking`.
 */
export abstract class NexusStatsApi {
  readonly previewCloud: boolean = false;
  abstract readonly cloudChanged$: Observable<void>;
  abstract updateCheck(): Promise<string | null>;
  abstract updateInstall(version: string): Promise<void>;
  abstract cloudStatus(): Promise<CloudStatus>;
  abstract cloudPortal(): Promise<void>;
  abstract cloudPair(code: string): Promise<void>;
  abstract cloudDisconnect(): Promise<void>;
  /** Emits whenever a synchronisation starts, succeeds or fails, whichever profile it is for. */
  abstract readonly syncStatus$: Observable<SyncStatusChanged>;
  /** Emits when stored statistics, activity or alerts of a profile changed: views must reload. */
  abstract readonly dataChanged$: Observable<DataChanged>;

  abstract bootstrap(): Promise<Bootstrap>;

  /** Looks up an account from a username or a profile URL, without following it. */
  abstract findAccount(query: string): Promise<Account>;
  /** In the order they were added. */
  abstract profiles(): Promise<Profile[]>;
  /**
   * Follows an account and shows it. Its first synchronisation goes on after the answer, and tells
   * its outcome like any other. An account that is already followed is only shown.
   */
  abstract addProfile(memberId: number): Promise<Profile[]>;
  abstract activateProfile(memberId: number): Promise<Profile[]>;
  /** Stops following and erases every stored statistic, activity and alert rule of the profile. */
  abstract removeProfile(memberId: number): Promise<Profile[]>;

  abstract dashboard(memberId: number): Promise<Dashboard>;
  /** @param day `YYYY-MM-DD`, local calendar. */
  abstract dailySummary(memberId: number, day: string): Promise<DailySummary>;
  abstract mods(memberId: number): Promise<ModOverview[]>;
  abstract modDetail(memberId: number, uid: string): Promise<ModDetail>;
  /** Figures of a period and of some mods, compared with the period before. */
  abstract analytics(memberId: number, query: AnalyticsQuery): Promise<Analytics>;

  abstract activity(
    memberId: number,
    filter: ActivityFilter,
    cursor: string | null,
  ): Promise<ActivityPage>;
  abstract markActivityRead(memberId: number): Promise<void>;

  abstract alertRules(memberId: number): Promise<AlertRule[]>;
  /** @param id `null` to create a rule. */
  abstract saveAlertRule(
    memberId: number,
    id: number | null,
    draft: AlertRuleDraft,
  ): Promise<AlertRule>;
  abstract deleteAlertRule(memberId: number, id: number): Promise<void>;

  /** Channels and followed videos, as last read. Asks nothing to the platforms. */
  abstract videos(memberId: number): Promise<VideosOverview>;
  /** Every video of the channels, followed or not, most recently published first. */
  abstract videoLibrary(memberId: number): Promise<Video[]>;
  /** Follows each video and replaces the mods it is about. All or nothing. */
  abstract followVideos(memberId: number, links: VideoLink[]): Promise<void>;
  /** Erases their figures and what they were linked to. All or nothing. */
  abstract unfollowVideos(memberId: number, videoIds: number[]): Promise<void>;
  abstract videoHistory(memberId: number, videoId: number): Promise<VideoHistory>;
  /** Followed videos about a mod. */
  abstract modVideos(memberId: number, modUid: string): Promise<ModVideos>;
  /**
   * Reads the connected platforms now. Rejects with the first failure, once all of them were tried;
   * each channel keeps its own.
   */
  abstract readVideos(memberId: number): Promise<void>;

  /** Platforms that can be connected, shared by every profile. */
  abstract platformAccess(): Promise<PlatformAccess[]>;
  /**
   * Resolves once the user agreed in the browser and the videos were listed: it may take minutes.
   * Replaces the channel of that platform, if any. Rejects with `platformRefused` when what the user
   * gave is not accepted, and with `connectionInterrupted` when it is cancelled or never answered.
   */
  abstract connectPlatform(
    memberId: number,
    platform: Platform,
    grant: AccessGrant,
  ): Promise<Channel>;
  /** Does nothing when no connection is pending. */
  abstract cancelConnection(): Promise<void>;
  /** Withdraws the access, then erases everything read with it. */
  abstract disconnectPlatform(memberId: number, platform: Platform): Promise<void>;

  /** All or nothing, for today. */
  abstract recordModPosts(memberId: number, readings: ModPostsReading[]): Promise<void>;

  /** Shared by every profile. */
  abstract updateSettings(settings: Settings): Promise<Settings>;
  abstract sendTestNotification(): Promise<void>;

  abstract syncNow(memberId: number): Promise<SyncReport>;

  /** Opens a page of Nexus Mods, of the project, or of a video or its author, in the system browser. */
  abstract openExternal(url: string): Promise<void>;
}
