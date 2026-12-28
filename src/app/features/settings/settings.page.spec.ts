import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import { NavController } from '@ionic/angular';

import { deferred } from '../../../testing/deferred';
import type { Scenario } from '../../../testing/fake/scenario';
import {
  fakeApi,
  FIRST_PROFILE,
  provideFakeApi,
  SECOND_PROFILE,
} from '../../../testing/provide-fake-api';
import { textOf } from '../../../testing/mount';
import { provideI18n } from '../../core/i18n/i18n.providers';
import { LanguageService } from '../../core/i18n/language.service';
import type { FormFactor } from '../../core/ipc/bindings/FormFactor';
import type { Settings } from '../../core/ipc/bindings/Settings';
import { SessionStore } from '../../core/state/session.store';
import { type ConfirmOptions, Dialogs } from '../../shared/dialog/dialogs';
import { Toasts } from '../../shared/toast/toasts';
import { SettingsPage } from './settings.page';

const navigateRoot = vi.fn(() => Promise.resolve(true));
const confirm = vi.fn<(options: ConfirmOptions) => Promise<boolean>>();

async function render(
  formFactor: FormFactor = 'desktop',
  scenario: Scenario = 'default',
  profileLimit = 10,
) {
  const api = fakeApi({ scenario });
  const bootstrap = await api.bootstrap();
  vi.spyOn(api, 'bootstrap').mockResolvedValue({ ...bootstrap, formFactor, profileLimit });
  TestBed.configureTestingModule({
    providers: [
      provideFakeApi(api),
      provideI18n(),
      provideRouter([]),
      { provide: NavController, useValue: { navigateRoot } },
      { provide: Dialogs, useValue: { confirm } },
    ],
  });
  await TestBed.inject(SessionStore).load();
  await TestBed.inject(LanguageService).init();
  const fixture = TestBed.createComponent(SettingsPage);
  await fixture.whenStable();
  const page = fixture.nativeElement as HTMLElement;
  const press = async (name: string) => {
    const buttons = [...page.querySelectorAll<HTMLElement>('app-profiles-panel button')];
    const button = buttons.find(
      (item) => (item.getAttribute('aria-label') ?? textOf(item)) === name,
    );
    if (!button) {
      throw new Error(`No button "${name}"`);
    }
    button.click();
    await new Promise((resolve) => setTimeout(resolve, 5));
    await fixture.whenStable();
  };
  return { api, page, press };
}

describe('settings', () => {
  beforeEach(() => {
    navigateRoot.mockClear();
    confirm.mockReset();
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

  it('leaves the unlisted videos out when asked to', async () => {
    const { api, page } = await render();
    const save = vi.spyOn(api, 'updateSettings');
    const unlisted = page.querySelector<HTMLElement>('app-videos-panel [role=switch]');
    expect(unlisted?.getAttribute('aria-checked')).toBe('true');
    expect(page.textContent).toContain('Private videos never are');

    unlisted?.click();
    await vi.waitFor(() => expect(unlisted?.getAttribute('aria-checked')).toBe('false'));
    expect(save).toHaveBeenCalledWith(expect.objectContaining({ followUnlistedVideos: false }));
  });

  it('erases nothing without a confirmation', async () => {
    const { api, press } = await render();
    const erase = vi.spyOn(api, 'removeProfile');
    confirm.mockResolvedValue(false);
    await press('Stop following LanternSmith');
    expect(confirm.mock.calls[0]?.[0]).toMatchObject({
      heading: 'Stop following LanternSmith?',
      message: expect.stringContaining('permanently erased') as string,
    });
    expect(erase).not.toHaveBeenCalled();
    expect(navigateRoot).not.toHaveBeenCalled();
  });

  it('goes back to the welcome screen once the last profile is removed', async () => {
    const { press } = await render();
    confirm.mockResolvedValue(true);
    await press('Stop following LanternSmith');
    await vi.waitFor(() => expect(navigateRoot).toHaveBeenCalledWith('/welcome'));
    expect(TestBed.inject(SessionStore).account()).toBeNull();
  });

  it('removes a profile that is not on screen without leaving the page', async () => {
    const { api, page, press } = await render('desktop', 'two-profiles');
    const erase = vi.spyOn(api, 'removeProfile');
    const access = vi.spyOn(api, 'platformAccess');
    document.body.append(page);
    confirm.mockResolvedValue(true);
    await press('Stop following PewterHeron');
    expect(erase).toHaveBeenCalledExactlyOnceWith(SECOND_PROFILE);
    // Its channel may have been the last one to use a client.
    expect(access).toHaveBeenCalledOnce();
    expect(page.querySelectorAll('app-profile-row')).toHaveLength(1);
    expect(navigateRoot).not.toHaveBeenCalled();
    expect(TestBed.inject(SessionStore).account()?.memberId).toBe(FIRST_PROFILE);
    // The row that had the focus is gone.
    expect(textOf(document.activeElement)).toBe('Add a profile');
    page.remove();
  });

  it('does not offer to show a profile that is being removed', async () => {
    const { api, page, press } = await render('desktop', 'two-profiles');
    vi.spyOn(api, 'removeProfile').mockReturnValue(deferred<never>().promise);
    confirm.mockResolvedValue(true);
    await press('Stop following PewterHeron');
    expect(confirm.mock.calls[0]?.[0].message).toContain('and your other profiles are kept');
    const show = page.querySelector<HTMLButtonElement>('[aria-label="Show PewterHeron"]');
    expect(show?.disabled).toBe(true);
  });

  it('does not speak of other profiles when there is only one', async () => {
    const { page, press } = await render();
    confirm.mockResolvedValue(false);
    await press('Stop following LanternSmith');
    expect(confirm.mock.calls[0]?.[0].message).toMatch(/Your settings are kept\.$/);
    expect(textOf(page.querySelector('app-profile-row'))).not.toContain('On screen');
  });

  it('opens the dashboard of the profile to show', async () => {
    const { press } = await render('desktop', 'two-profiles');
    await press('Show PewterHeron');
    expect(TestBed.inject(SessionStore).account()?.memberId).toBe(SECOND_PROFILE);
    expect(navigateRoot).toHaveBeenCalledWith('/dashboard');
  });

  it('explains why no other profile can be added', async () => {
    const { page } = await render('desktop', 'default', 1);
    const add = [...page.querySelectorAll('button')].find(
      (button) => textOf(button) === 'Add a profile',
    );
    expect(add?.disabled).toBe(true);
    expect(page.textContent).toContain('You follow 1 profiles, which is the maximum.');
  });
});
