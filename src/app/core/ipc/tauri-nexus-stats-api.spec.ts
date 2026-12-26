import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';

import type { AlertRuleDraft } from './bindings/AlertRuleDraft';
import type { AnalyticsQuery } from './bindings/AnalyticsQuery';
import type { Settings } from './bindings/Settings';
import { TauriNexusStatsApi } from './tauri-nexus-stats-api';

const draft: AlertRuleDraft = {
  modUid: null,
  trigger: { type: 'newEndorsement' },
  enabled: true,
};
const query: AnalyticsQuery = { period: { type: 'days', count: 30 }, scope: { type: 'all' } };
const memberId = 7;
const settings = { language: 'en' } as Settings;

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
