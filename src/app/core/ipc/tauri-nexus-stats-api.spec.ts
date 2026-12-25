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
const settings = { language: 'en' } as Settings;

/** Name and arguments of each command, as declared in `src-tauri/src/commands.rs`. */
const CALLS: [string, unknown, (api: TauriNexusStatsApi) => Promise<unknown>][] = [
  ['bootstrap', {}, (api) => api.bootstrap()],
  ['find_account', { query: 'x' }, (api) => api.findAccount('x')],
  ['track_account', { memberId: 7 }, (api) => api.trackAccount(7)],
  ['untrack_account', {}, (api) => api.untrackAccount()],
  ['dashboard', {}, (api) => api.dashboard()],
  ['daily_summary', { day: '2026-03-15' }, (api) => api.dailySummary('2026-03-15')],
  ['mods', {}, (api) => api.mods()],
  ['mod_detail', { uid: 'u' }, (api) => api.modDetail('u')],
  ['analytics', { query }, (api) => api.analytics(query)],
  ['activity', { filter: 'all', cursor: null }, (api) => api.activity('all', null)],
  ['mark_activity_read', {}, (api) => api.markActivityRead()],
  ['alert_rules', {}, (api) => api.alertRules()],
  ['save_alert_rule', { id: null, draft }, (api) => api.saveAlertRule(null, draft)],
  ['delete_alert_rule', { id: 3 }, (api) => api.deleteAlertRule(3)],
  ['update_settings', { settings }, (api) => api.updateSettings(settings)],
  ['send_test_notification', {}, (api) => api.sendTestNotification()],
  ['sync_now', {}, (api) => api.syncNow()],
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
