import { TestBed } from '@angular/core/testing';
import { vi } from 'vitest';

import { closeApp, openApp, PATIENCE, rest } from '../../testing/open-app';
import { fakeApi, FIRST_PROFILE, SECOND_PROFILE } from '../../testing/provide-fake-api';
import { fill } from '../../testing/submit';
import { POSTS_SHOWN } from '../core/state/posts-shown';
import { SessionStore } from '../core/state/session.store';
import { Dialogs } from '../shared/dialog/dialogs';

/** Posts are shown so that their page can be reached. */
const POSTS = [{ provide: POSTS_SHOWN, useValue: true }];

const PAGES = [
  {
    url: '/mods/posts',
    enter: (root: HTMLElement) => {
      fill(root.querySelector<HTMLInputElement>('app-count-field input') ?? undefined, '77');
    },
    kept: (root: HTMLElement) =>
      root.querySelector<HTMLInputElement>('app-count-field input')?.value === '77',
  },
  {
    url: '/videos/add',
    enter: (root: HTMLElement) => {
      root.querySelector<HTMLElement>('app-pick-list li input')?.click();
    },
    kept: (root: HTMLElement) => root.querySelectorAll('app-picked-lines li').length === 1,
  },
];

// A change of profile builds the pages again without going through their guard.
describe('switching profiles with something unsaved', { timeout: 30_000 }, () => {
  afterEach(closeApp);

  it.each(PAGES)('asks first on $url', async ({ url, enter, kept }) => {
    const { press, root } = await openApp(url, fakeApi({ scenario: 'two-profiles' }), POSTS);
    const confirm = vi.spyOn(TestBed.inject(Dialogs), 'confirm');
    const shown = () => TestBed.inject(SessionStore).account()?.memberId;
    enter(root);
    await rest();

    confirm.mockResolvedValueOnce(false);
    press('app-profile-option', 'PewterHeron');
    await rest();
    expect(confirm).toHaveBeenCalledOnce();
    expect(shown()).toBe(FIRST_PROFILE);
    expect(kept(root)).toBe(true);

    confirm.mockResolvedValueOnce(true);
    press('app-profile-option', 'PewterHeron');
    await vi.waitFor(() => expect(shown()).toBe(SECOND_PROFILE), PATIENCE);
    await rest();
    expect(confirm).toHaveBeenCalledTimes(2);
    expect(kept(root)).toBe(false);
  });

  it('does not ask when nothing would be lost', async () => {
    const { press } = await openApp('/mods/posts', fakeApi({ scenario: 'two-profiles' }), POSTS);
    const confirm = vi.spyOn(TestBed.inject(Dialogs), 'confirm');
    press('app-profile-option', 'PewterHeron');
    const shown = () => TestBed.inject(SessionStore).account()?.memberId;
    await vi.waitFor(() => expect(shown()).toBe(SECOND_PROFILE), PATIENCE);
    expect(confirm).not.toHaveBeenCalled();
  });
});
