import { TestBed } from '@angular/core/testing';
import { NavController } from '@ionic/angular';

import { deferred } from '../../../testing/deferred';
import { fakeApi, provideFakeApi } from '../../../testing/provide-fake-api';
import { provideI18n } from '../../core/i18n/i18n.providers';
import { LanguageService } from '../../core/i18n/language.service';
import type { FormFactor } from '../../core/ipc/bindings/FormFactor';
import type { Settings } from '../../core/ipc/bindings/Settings';
import { SessionStore } from '../../core/state/session.store';
import { Dialogs } from '../../shared/dialog/dialogs';
import { Toasts } from '../../shared/toast/toasts';
import { SettingsPage } from './settings.page';

const navigateRoot = vi.fn(() => Promise.resolve(true));
const confirm = vi.fn<() => Promise<boolean>>();

async function render(formFactor: FormFactor = 'desktop') {
  const api = fakeApi();
  const bootstrap = await api.bootstrap();
  vi.spyOn(api, 'bootstrap').mockResolvedValue({ ...bootstrap, formFactor });
  TestBed.configureTestingModule({
    providers: [
      provideFakeApi(api),
      provideI18n(),
      { provide: NavController, useValue: { navigateRoot } },
      { provide: Dialogs, useValue: { confirm } },
    ],
  });
  await TestBed.inject(SessionStore).load();
  await TestBed.inject(LanguageService).init();
  const fixture = TestBed.createComponent(SettingsPage);
  await fixture.whenStable();
  const page = fixture.nativeElement as HTMLElement;
  const untrack = async () => {
    page.querySelector<HTMLElement>('.nsd-button--danger')?.click();
    await new Promise((resolve) => setTimeout(resolve, 5));
  };
  return { api, page, untrack };
}

describe('settings', () => {
  beforeEach(() => {
    navigateRoot.mockClear();
  });

  it('offers the system settings on a computer only', async () => {
    const desktop = await render();
    expect(desktop.page.textContent).toContain('Open at startup');
    TestBed.resetTestingModule();
    const mobile = await render('mobile');
    expect(mobile.page.textContent).not.toContain('Open at startup');
  });

  it('switches back when the system refuses to open the app at startup', async () => {
    const { api, page } = await render();
    const answer = deferred<Settings>();
    vi.spyOn(api, 'updateSettings').mockReturnValue(answer.promise);
    const startup = page.querySelector('app-system-panel [role=switch]');
    (startup as HTMLElement).click();
    await vi.waitFor(() => expect(startup?.getAttribute('aria-checked')).toBe('true'));

    answer.reject({ code: 'system', message: 'access denied' });
    await vi.waitFor(() => expect(startup?.getAttribute('aria-checked')).toBe('false'));
    expect(TestBed.inject(Toasts).visible()).toMatchObject([{ tone: 'danger' }]);
    expect(TestBed.inject(SessionStore).settings()?.launchAtStartup).toBe(false);
  });

  it('erases nothing without a confirmation', async () => {
    const { api, untrack } = await render();
    const erase = vi.spyOn(api, 'untrackAccount');
    confirm.mockResolvedValue(false);
    await untrack();
    expect(erase).not.toHaveBeenCalled();
    expect(navigateRoot).not.toHaveBeenCalled();
  });

  it('goes back to the welcome screen once the account is forgotten', async () => {
    const { untrack } = await render();
    confirm.mockResolvedValue(true);
    await untrack();
    await vi.waitFor(() => expect(navigateRoot).toHaveBeenCalledWith('/welcome'));
    expect(TestBed.inject(SessionStore).account()).toBeNull();
  });
});
