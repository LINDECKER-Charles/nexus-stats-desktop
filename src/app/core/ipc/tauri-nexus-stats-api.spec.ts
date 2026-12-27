import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';

import type { AlertRuleDraft } from './bindings/AlertRuleDraft';
import type { AnalyticsQuery } from './bindings/AnalyticsQuery';
import type { Settings } from './bindings/Settings';
import type { SocialAccountDraft } from './bindings/SocialAccountDraft';
import type { VideoDraft } from './bindings/VideoDraft';
import type { VideoReading } from './bindings/VideoReading';
import { TauriNexusStatsApi } from './tauri-nexus-stats-api';

const draft: AlertRuleDraft = {
  modUid: null,
  trigger: { type: 'newEndorsement' },
  enabled: true,
};
const query: AnalyticsQuery = { period: { type: 'days', count: 30 }, scope: { type: 'all' } };
const memberId = 7;
const settings = { language: 'en' } as Settings;
const account: SocialAccountDraft = { url: 'https://www.youtube.com/@some', name: '' };
const video = { title: 'Some video' } as VideoDraft;
const figures: VideoReading[] = [{ videoId: 4, counts: { views: 1, likes: null, comments: null } }];
const posts = [{ modUid: 'u', posts: 2 }];

/** Name and arguments of each command, as declared in `src-tauri/src/commands.rs`. */
const CALLS: [string, unknown, (api: TauriNexusStatsApi) => Promise<unknown>][] = [
  ['bootstrap', {}, (api) => api.bootstrap()],
  ['find_account', { query: 'x' }, (api) => api.findAccount('x')],
  ['profiles', {}, (api) => api.profiles()],
  ['add_profile', { memberId }, (api) => api.addProfile(7)],
  ['activate_profile', { memberId }, (api) => api.activateProfile(7)],
  ['remove_profile', { memberId }, (api) => api.removeProfile(7)],
  ['dashboard', { memberId }, (api) => api.dashboard(7)],
  ['daily_summary', { memberId, day: '2026-03-15' }, (api) => api.dailySummary(7, '2026-03-15')],
  ['mods', { memberId }, (api) => api.mods(7)],
  ['mod_detail', { memberId, uid: 'u' }, (api) => api.modDetail(7, 'u')],
  ['analytics', { memberId, query }, (api) => api.analytics(7, query)],
  ['activity', { memberId, filter: 'all', cursor: null }, (api) => api.activity(7, 'all', null)],
  ['mark_activity_read', { memberId }, (api) => api.markActivityRead(7)],
  ['alert_rules', { memberId }, (api) => api.alertRules(7)],
  ['save_alert_rule', { memberId, id: null, draft }, (api) => api.saveAlertRule(7, null, draft)],
  ['delete_alert_rule', { memberId, id: 3 }, (api) => api.deleteAlertRule(7, 3)],
  ['social_overview', { memberId }, (api) => api.socialOverview(7)],
  [
    'save_social_account',
    { memberId, id: null, draft: account },
    (api) => api.saveSocialAccount(7, null, account),
  ],
  ['delete_social_account', { memberId, id: 2 }, (api) => api.deleteSocialAccount(7, 2)],
  [
    'record_followers',
    { memberId, accountId: 2, followers: 90 },
    (api) => api.recordFollowers(7, 2, 90),
  ],
  ['preview_video', { memberId, link: 'x' }, (api) => api.previewVideo(7, 'x')],
  ['save_video', { memberId, id: 4, draft: video }, (api) => api.saveVideo(7, 4, video)],
  ['delete_video', { memberId, id: 4 }, (api) => api.deleteVideo(7, 4)],
  [
    'record_video_stats',
    { memberId, readings: figures },
    (api) => api.recordVideoStats(7, figures),
  ],
  ['mod_videos', { memberId, modUid: 'u' }, (api) => api.modVideos(7, 'u')],
  ['record_mod_posts', { memberId, readings: posts }, (api) => api.recordModPosts(7, posts)],
  ['update_settings', { settings }, (api) => api.updateSettings(settings)],
  ['send_test_notification', {}, (api) => api.sendTestNotification()],
  ['sync_now', { memberId }, (api) => api.syncNow(7)],
];

describe('TauriNexusStatsApi', () => {
  afterEach(() => {
    clearMocks();
  });

  it.each(CALLS)('calls %s', async (command, args, call) => {
    const received: unknown[] = [];
    mockIPC((name, payload) => {
      received.push([name, payload]);
    });
    await call(new TauriNexusStatsApi());
    expect(received).toEqual([[command, args]]);
  });
});
