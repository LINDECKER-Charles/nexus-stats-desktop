import { TestBed } from '@angular/core/testing';

import { deferred } from '../../../testing/deferred';
import { fakeApi, provideFakeApi } from '../../../testing/provide-fake-api';
import { provideI18n } from '../../core/i18n/i18n.providers';
import type { Settings } from '../../core/ipc/bindings/Settings';
import { SessionStore } from '../../core/state/session.store';
import { Toasts } from '../../shared/toast/toasts';
import { SettingsEditor } from './settings-editor';

async function setup() {
  const api = fakeApi();
  TestBed.configureTestingModule({
    providers: [provideFakeApi(api), provideI18n(), SettingsEditor],
  });
  const session = TestBed.inject(SessionStore);
  await session.load();
  return { api, session, editor: TestBed.inject(SettingsEditor), toasts: TestBed.inject(Toasts) };
}

describe('settings editor', () => {
  it('shows a change before it is stored', async () => {
    const { api, session, editor } = await setup();
    const answer = deferred<Settings>();
    vi.spyOn(api, 'updateSettings').mockReturnValue(answer.promise);

    const saved = editor.save({ syncIntervalMinutes: 60 });
    expect(editor.settings()?.syncIntervalMinutes).toBe(60);
    expect(session.settings()?.syncIntervalMinutes).toBe(30);

    answer.reject({ code: 'storage', message: 'disk full' });
    await saved;
    expect(editor.settings()?.syncIntervalMinutes).toBe(30);
  });

  it('keeps every one of several quick changes', async () => {
    const { session, editor, toasts } = await setup();
    await Promise.all([
      editor.save({ closeToTray: false }),
      editor.save({ syncIntervalMinutes: 120 }),
      editor.save({ closeToTray: true }),
      editor.save({ dailyDigestTime: '07:30' }),
    ]);
    expect(session.settings()).toMatchObject({
      closeToTray: true,
      syncIntervalMinutes: 120,
      dailyDigestTime: '07:30',
    });
    expect(toasts.visible()).toHaveLength(1);
  });

  it('goes on saving after a failure', async () => {
    const { api, session, editor, toasts } = await setup();
    vi.spyOn(api, 'updateSettings').mockRejectedValueOnce({ code: 'storage', message: '' });
    await Promise.all([
      editor.save({ launchAtStartup: true }),
      editor.save({ notificationsEnabled: false }),
    ]);
    expect(session.settings()).toMatchObject({
      launchAtStartup: false,
      notificationsEnabled: false,
    });
    expect(toasts.visible().map(({ tone }) => tone)).toEqual(['danger', 'success']);
  });

  it('confirms in the language just chosen', async () => {
    const { editor, toasts } = await setup();
    await editor.save({ language: 'en' });
    await editor.save({ language: 'fr' });
    expect(toasts.visible().map(({ message }) => message)).toEqual(['Réglages enregistrés']);
  });
});
