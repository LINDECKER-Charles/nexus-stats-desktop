import { TestBed } from '@angular/core/testing';

import { deferred } from '../../../testing/deferred';
import { mount } from '../../../testing/mount';
import { fakeApi, SECOND_PROFILE } from '../../../testing/provide-fake-api';
import { SessionStore } from '../../core/state/session.store';
import { Toasts } from '../../shared/toast/toasts';
import { ActivityPage } from './activity.page';

async function markAllRead() {
  const api = fakeApi({ scenario: 'two-profiles' });
  const answer = deferred<undefined>();
  vi.spyOn(api, 'markActivityRead').mockReturnValueOnce(answer.promise);
  const { fixture, root } = await mount(ActivityPage, {}, api);
  fixture.componentInstance.ionViewWillEnter();
  const button = () => root.querySelector<HTMLElement>('app-page-header button');
  await vi.waitFor(() => expect(button()).not.toBeNull());
  button()?.click();
  return {
    fail: async () => {
      answer.reject({ code: 'storage', message: '' });
      await new Promise((resolve) => setTimeout(resolve, 5));
    },
    toasts: TestBed.inject(Toasts),
  };
}

describe('marking the activity as read', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('says when it failed', async () => {
    const { fail, toasts } = await markAllRead();
    await fail();
    expect(toasts.visible()).toMatchObject([{ tone: 'danger' }]);
  });

  it('does not blame the next profile for a failure', async () => {
    const { fail, toasts } = await markAllRead();
    await TestBed.inject(SessionStore).activateProfile(SECOND_PROFILE);
    await fail();
    expect(toasts.visible()).toEqual([]);
  });
});
