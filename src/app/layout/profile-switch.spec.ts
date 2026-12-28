import { Location } from '@angular/common';
import { TestBed } from '@angular/core/testing';

import { textOf } from '../../testing/mount';
import { closeApp, openApp, PATIENCE, rest } from '../../testing/open-app';
import { fakeApi, FIRST_PROFILE, SECOND_PROFILE } from '../../testing/provide-fake-api';
import { POSTS_SHOWN } from '../core/state/posts-shown';
import { SessionStore } from '../core/state/session.store';

const POSTS = [{ provide: POSTS_SHOWN, useValue: true }];

async function open(url: string) {
  const api = fakeApi({ scenario: 'two-profiles' });
  // Posts are shown so that their page can be reached.
  return { api, ...(await openApp(url, api, POSTS)) };
}

// The first one loads the code of every screen, which takes a while on a busy machine.
describe('switching profiles from the account menu', { timeout: 30_000 }, () => {
  afterEach(closeApp);

  it.each([
    ['/dashboard', ['dailySummary', 'dashboard']],
    ['/mods', ['mods']],
    ['/mods/posts', ['mods']],
    ['/videos', ['mods', 'platformAccess', 'videos']],
    ['/videos/add', ['mods', 'platformAccess', 'videoLibrary', 'videos']],
    ['/analytics', ['analytics', 'mods']],
    ['/activity', ['activity']],
    ['/alerts', ['alertRules', 'mods']],
    ['/settings', ['platformAccess', 'videos']],
  ])('loads %s once for the new one, then nothing', async (url, expected) => {
    const { forget, press, requests, router } = await open(url);
    for (const [name, memberId] of [
      ['PewterHeron', SECOND_PROFILE],
      ['LanternSmith', FIRST_PROFILE],
    ] as const) {
      forget();
      // The platforms are the same for every profile.
      const wanted = expected.map((read) =>
        read === 'platformAccess' ? read : `${read}:${memberId}`,
      );
      press('app-profile-option', name);
      await vi.waitFor(() => expect(requests()).toEqual(wanted), PATIENCE);
      await rest();
      expect(requests()).toEqual(wanted);
      expect(TestBed.inject(SessionStore).account()?.memberId).toBe(memberId);
      expect(router.url).toBe(url);
    }
  });

  it('leaves the page of a mod that the other one does not have', async () => {
    const { api, forget, press, requests, router } = await open('/mods');
    const [mod] = await api.mods(FIRST_PROFILE);
    await router.navigateByUrl(`/mods/${mod?.uid ?? ''}`);
    await rest();
    forget();
    press('app-profile-option', 'PewterHeron');
    const ofTheNewOne = () => requests().filter((request) => !request.endsWith(`${FIRST_PROFILE}`));
    await vi.waitFor(() => expect(ofTheNewOne()).toEqual([`mods:${SECOND_PROFILE}`]), PATIENCE);
    await rest();
    expect(ofTheNewOne()).toEqual([`mods:${SECOND_PROFILE}`]);
    expect(router.url).toBe('/mods');
  });

  it('leaves the page of a video, whose number means another one there', async () => {
    const { press, requests, router } = await open('/videos/2');
    press('app-profile-option', 'PewterHeron');
    await vi.waitFor(() => expect(router.url).toBe('/videos'), PATIENCE);
    await rest();
    expect(TestBed.inject(SessionStore).account()?.memberId).toBe(SECOND_PROFILE);
    expect(requests()).not.toContain(`videoHistory:${SECOND_PROFILE}`);
  });

  it('tells which one is on screen, and what is unread for the other', async () => {
    const { press, root } = await open('/settings');
    const options = () =>
      [...root.querySelectorAll('app-profile-option button')].map((option) => ({
        text: textOf(option),
        current: option.getAttribute('aria-current'),
      }));
    expect(options()).toEqual([
      { text: 'LanternSmith Nexus Mods · Banned', current: 'true' },
      { text: 'PewterHeron Nexus Mods · Not banned 5, 5 unread items', current: null },
    ]);
    press('app-profile-option', 'PewterHeron');
    await vi.waitFor(
      () =>
        expect(options()[1]).toEqual({
          text: 'PewterHeron Nexus Mods · Not banned',
          current: 'true',
        }),
      PATIENCE,
    );
    expect(textOf(root.querySelector('app-account-menu [role=status]'))).toBe(
      'Showing the profile PewterHeron',
    );
  });

  it('keeps the focus on the page when the profile on screen is removed', async () => {
    const { root } = await open('/settings');
    root.querySelector<HTMLElement>('app-profile-row button')?.focus();
    expect(root.querySelector('app-profile-row')?.contains(document.activeElement)).toBe(true);
    await TestBed.inject(SessionStore).removeProfile(FIRST_PROFILE);
    const focused = () => document.activeElement?.getAttribute('aria-label');
    await vi.waitFor(() => expect(focused()).toBe('Account: PewterHeron'), PATIENCE);
  });

  it('leaves no way back to a mod of the previous one', async () => {
    const { api, press, root, router } = await open('/dashboard');
    const [mod] = await api.mods(FIRST_PROFILE);
    await router.navigateByUrl(`/mods/${mod?.uid ?? ''}`);
    await rest();
    press('app-profile-option', 'PewterHeron');
    await vi.waitFor(() => expect(router.url).toBe('/mods'), PATIENCE);
    await rest();
    TestBed.inject(Location).back();
    await vi.waitFor(() => expect(router.url).toBe('/dashboard'), PATIENCE);
    expect(root.querySelector('app-mod-detail-page')).toBeNull();
  });

  it('announces the change wherever it was asked from', async () => {
    const { press, root } = await open('/settings');
    const status = () => textOf(root.querySelector('app-account-menu [role=status]'));
    expect(status()).toBe('');
    press('app-profile-row', 'Show PewterHeron');
    await vi.waitFor(() => expect(status()).toBe('Showing the profile PewterHeron'), PATIENCE);
    await TestBed.inject(SessionStore).removeProfile(SECOND_PROFILE);
    await vi.waitFor(() => expect(status()).toBe('Showing the profile LanternSmith'), PATIENCE);
  });

  it('ends on the last one asked for', async () => {
    const { press, root } = await open('/dashboard');
    press('app-profile-option', 'PewterHeron');
    press('app-profile-option', 'LanternSmith');
    await rest();
    expect(TestBed.inject(SessionStore).account()?.memberId).toBe(FIRST_PROFILE);
    const owner = () => textOf(root.querySelector('app-account-hero'));
    await vi.waitFor(() => expect(owner()).toContain('LanternSmith'), PATIENCE);
  });

  it('names the one on screen in the page only when there are several', async () => {
    const { root } = await open('/dashboard');
    const owner = () => root.querySelector('.place__owner');
    expect(textOf(owner())).toBe('LanternSmith');
    await TestBed.inject(SessionStore).removeProfile(SECOND_PROFILE);
    await vi.waitFor(() => expect(owner()).toBeNull(), PATIENCE);
  });
});
