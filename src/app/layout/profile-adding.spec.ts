import { TestBed } from '@angular/core/testing';

import { deferred } from '../../testing/deferred';
import { textOf } from '../../testing/mount';
import { closeApp, openApp, PATIENCE, rest } from '../../testing/open-app';
import { fakeApi, FIRST_PROFILE, SECOND_PROFILE } from '../../testing/provide-fake-api';
import type { Profile } from '../core/ipc/bindings/Profile';
import type { SyncReport } from '../core/ipc/bindings/SyncReport';
import { ProfileNavigation } from '../core/routing/profile-navigation';
import { SessionStore } from '../core/state/session.store';
import { Toasts } from '../shared/toast/toasts';

const FORM = 'app-onboarding-page';

/** On the form, once the page it was opened from is gone. */
async function openForm(from: string) {
  const api = fakeApi();
  const app = await openApp(from, api);
  const { press, root, router } = app;
  press('app-account-menu', 'Add a profile');
  const title = () => textOf(root.querySelector(`${FORM} h1`));
  await vi.waitFor(() => expect(title()).toBe('Follow another account'), PATIENCE);
  expect(router.url).toBe('/add-profile');
  // Ionic only removes the page it leaves at the end of its transition.
  await vi.waitFor(() => expect(root.querySelector('app-shell-page')).toBeNull(), PATIENCE);
  const find = async (name: string) => {
    const field = root.querySelector<HTMLInputElement>(`${FORM} input`);
    if (field) {
      field.value = name;
    }
    field?.dispatchEvent(new Event('input'));
    root.querySelector(`${FORM} form`)?.dispatchEvent(new Event('submit', { cancelable: true }));
    await vi.waitFor(() => expect(title()).toBe(name), PATIENCE);
  };
  const focused = () => document.activeElement?.getAttribute('aria-label');
  return { api, ...app, find, focused };
}

const shown = () => TestBed.inject(SessionStore).account()?.memberId;

// The first one loads the code of every screen, which takes a while on a busy machine.
describe('adding a profile', { timeout: 30_000 }, () => {
  afterEach(closeApp);

  it('goes back to where it was asked from, with the focus on the menu', async () => {
    const { focused, press, root, router } = await openForm('/analytics');
    press(FORM, 'Back');
    await vi.waitFor(() => expect(router.url).toBe('/analytics'), PATIENCE);
    const page = () => root.querySelector('app-shell-page app-analytics-page');
    await vi.waitFor(() => expect(page()).not.toBeNull(), PATIENCE);
    expect(focused()).toBe('Account: LanternSmith');
  });

  it('shows its dashboard at once, and fills it after the first synchronisation', async () => {
    const { api, find, focused, press, root, router } = await openForm('/settings');
    const real = api.syncNow.bind(api);
    const go = deferred<undefined>();
    vi.spyOn(api, 'syncNow').mockImplementation(async (memberId) => {
      await go.promise;
      return real(memberId);
    });
    await find('PewterHeron');
    press(FORM, 'Follow this account');
    await vi.waitFor(() => expect(router.url).toBe('/dashboard'), PATIENCE);
    const page = () => textOf(root.querySelector('app-dashboard-page'));
    await vi.waitFor(() => expect(page()).toContain('first synchronisation'), PATIENCE);
    // Nobody counted anything yet, which is not zero.
    const tiles = [...root.querySelectorAll('app-account-hero .tile__value')].map(textOf);
    expect(tiles).toEqual(['—Not observed', '9,846', '—Not observed', '—Not observed']);
    expect(focused()).toBe('Account: PewterHeron');
    expect(shown()).toBe(SECOND_PROFILE);

    go.resolve(undefined);
    const activity = () => root.querySelector('app-recent-activity');
    await vi.waitFor(() => expect(activity()).not.toBeNull(), PATIENCE);
  });

  it('keeps the profile when its first synchronisation fails', async () => {
    const { api, find, press, router } = await openForm('/settings');
    vi.spyOn(api, 'syncNow').mockRejectedValue({ code: 'network', message: '' });
    await find('PewterHeron');
    press(FORM, 'Follow this account');
    await vi.waitFor(() => expect(router.url).toBe('/dashboard'), PATIENCE);
    expect(shown()).toBe(SECOND_PROFILE);
  });

  it('goes back to the same place when it was asked for twice', async () => {
    const { press, router } = await openForm('/analytics');
    await TestBed.inject(ProfileNavigation).add();
    press(FORM, 'Back');
    await vi.waitFor(() => expect(router.url).toBe('/analytics'), PATIENCE);
  });

  it('says that it failed even when the form was left', async () => {
    const { api, find, press, router } = await openForm('/alerts');
    const answer = deferred<Profile[]>();
    vi.spyOn(api, 'addProfile').mockReturnValueOnce(answer.promise);
    await find('PewterHeron');
    press(FORM, 'Follow this account');
    await rest();
    press(FORM, 'Back');
    await vi.waitFor(() => expect(router.url).toBe('/dashboard'), PATIENCE);
    answer.reject({ code: 'network', message: '' });
    const toasts = TestBed.inject(Toasts);
    await vi.waitFor(() => expect(toasts.visible()).toMatchObject([{ tone: 'danger' }]), PATIENCE);
    await rest();
    expect(router.url).toBe('/dashboard');
    expect(shown()).toBe(FIRST_PROFILE);
  });

  it('can be left before the answer, which then takes nobody away', async () => {
    const { api, find, press, router } = await openForm('/alerts');
    const answer = deferred<Profile[]>();
    const real = api.addProfile.bind(api);
    vi.spyOn(api, 'addProfile').mockReturnValueOnce(answer.promise);
    vi.spyOn(api, 'syncNow').mockReturnValue(deferred<SyncReport>().promise);
    await find('PewterHeron');
    press(FORM, 'Follow this account');
    await rest();
    press(FORM, 'Back');
    await vi.waitFor(() => expect(router.url).toBe('/dashboard'), PATIENCE);
    await router.navigateByUrl('/activity');
    expect(shown()).toBe(FIRST_PROFILE);

    answer.resolve(await real(SECOND_PROFILE));
    await vi.waitFor(() => expect(shown()).toBe(SECOND_PROFILE), PATIENCE);
    await rest();
    expect(router.url).toBe('/activity');
  });
});
