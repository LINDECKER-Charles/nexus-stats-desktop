import { TestBed } from '@angular/core/testing';

import { deferred } from '../../../../testing/deferred';
import { textOf } from '../../../../testing/mount';
import { closeApp, openApp, PATIENCE, rest } from '../../../../testing/open-app';
import { fakeApi, FIRST_PROFILE, SECOND_PROFILE } from '../../../../testing/provide-fake-api';
import { SessionStore } from '../../../core/state/session.store';

/** Every profile numbers its videos on its own: here, both have the same ids. */
async function open() {
  const api = fakeApi({ scenario: 'two-profiles' });
  const overview = await api.socialOverview(FIRST_PROFILE);
  const videos = overview.videos.map((video, index) => ({ ...video, title: `Pewter ${index}` }));
  const read = api.socialOverview.bind(api);
  vi.spyOn(api, 'socialOverview').mockImplementation((memberId) =>
    memberId === SECOND_PROFILE ? Promise.resolve({ ...overview, videos }) : read(memberId),
  );
  const { root } = await openApp('/videos/figures', api);
  const inputs = () => [...root.querySelectorAll<HTMLInputElement>('app-count-field input')];
  const type = (text: string) => {
    for (const input of inputs()) {
      input.value = text;
      input.dispatchEvent(new Event('input'));
    }
  };
  const switchProfile = async () => {
    await TestBed.inject(SessionStore).activateProfile(SECOND_PROFILE);
    await vi.waitFor(() => expect(textOf(root)).toContain('Pewter 1'), PATIENCE);
    await rest();
  };
  const save = () => {
    root.querySelector('form')?.dispatchEvent(new Event('submit', { cancelable: true }));
  };
  const texts = () => inputs().map((input) => input.value);
  return { api, root, save, switchProfile, texts, type };
}

describe('figures typed under another profile', { timeout: 30_000 }, () => {
  afterEach(closeApp);

  it('are neither shown nor sent once the profile changed', async () => {
    const { api, root, save, switchProfile, texts, type } = await open();
    const send = vi.spyOn(api, 'recordVideoStats');
    type('77');
    await switchProfile();
    expect(texts().every((text) => text === '')).toBe(true);
    expect(textOf(root.querySelector('.bar__count'))).toBe('0 numbers typed');
    save();
    await rest();
    expect(send).not.toHaveBeenCalled();
  });

  it.each(['saved', 'refused'])('do not touch those of the new one when %s late', async (end) => {
    const { api, root, save, switchProfile, texts, type } = await open();
    const answer = deferred<undefined>();
    vi.spyOn(api, 'recordVideoStats').mockReturnValueOnce(answer.promise);
    type('77');
    save();
    await switchProfile();
    type('5');
    if (end === 'saved') {
      answer.resolve(undefined);
    } else {
      answer.reject({ code: 'storage', message: '' });
    }
    await rest();
    expect(texts().every((text) => text === '5')).toBe(true);
    expect(root.querySelector('.failure')).toBeNull();
    expect(root.querySelector('app-toast-outlet [role=status]')?.textContent ?? '').not.toContain(
      'saved',
    );
  });
});
