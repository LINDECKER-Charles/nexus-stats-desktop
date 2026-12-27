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

  /** Social accounts and videos of the profile, with the figures that the user typed. */
  abstract socialOverview(memberId: number): Promise<SocialOverview>;
  /**
   * Rejects with `shortLink` or `unsupportedLink` when the link does not name an account, and with
   * `alreadyExists` when that account is already recorded.
   *
   * @param id `null` to add an account.
   */
  abstract saveSocialAccount(
    memberId: number,
    id: number | null,
    draft: SocialAccountDraft,
  ): Promise<SocialAccount>;
  /** Its videos stay, without an account. */
  abstract deleteSocialAccount(memberId: number, id: number): Promise<void>;
  /** For today: typed again on the same day, it replaces the first number. */
  abstract recordFollowers(memberId: number, accountId: number, followers: number): Promise<void>;
  /**
   * Tells what a pasted link leads to. Rejects with `shortLink` or `unsupportedLink` when it does
   * not name a video, but not when its title cannot be found: the user then types it.
   */
  abstract previewVideo(memberId: number, link: string): Promise<VideoPreview>;
  /**
   * Rejects like `previewVideo`, and with `alreadyExists` when that video is already recorded.
   *
   * @param id `null` to add a video.
   */
  abstract saveVideo(memberId: number, id: number | null, draft: VideoDraft): Promise<Video>;
  /** Erases its figures too. */
  abstract deleteVideo(memberId: number, id: number): Promise<void>;
  /** All or nothing, for today. A counter left `null` keeps what was typed before. */
  abstract recordVideoStats(memberId: number, readings: VideoReading[]): Promise<void>;
  /** Videos attached to a mod, with everything typed about them. */
  abstract modVideos(memberId: number, modUid: string): Promise<ModVideos>;
  /** All or nothing, for today. */
  abstract recordModPosts(memberId: number, readings: ModPostsReading[]): Promise<void>;

  /** Shared by every profile. */
  abstract updateSettings(settings: Settings): Promise<Settings>;
  abstract sendTestNotification(): Promise<void>;

  abstract syncNow(memberId: number): Promise<SyncReport>;

  /** Opens a page of Nexus Mods, of the project, or of a video or its author, in the system browser. */
  abstract openExternal(url: string): Promise<void>;
}
