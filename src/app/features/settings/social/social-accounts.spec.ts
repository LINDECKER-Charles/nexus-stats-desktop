import { TestBed } from '@angular/core/testing';

import { stubDialogs } from '../../../../testing/fake-dialogs';
import { mount, textOf } from '../../../../testing/mount';
import { fakeApi, FIRST_PROFILE, SECOND_PROFILE } from '../../../../testing/provide-fake-api';
import { DialogRef } from '../../../shared/dialog/dialog-ref';
import { SocialAccountDialog } from './social-account-dialog';
import { SocialAccounts } from './social-accounts';

const LINK = 'https://www.instagram.com/pewter.heron';

async function unfold(memberId: number) {
  const api = fakeApi({ scenario: 'two-profiles' });
  const owner = (await api.profiles()).find((item) => item.account.memberId === memberId)?.account;
  const reads = vi.spyOn(api, 'socialOverview');
  const dialogs = stubDialogs();
  const { fixture, root } = await mount(SocialAccounts, { owner }, api);
  expect(reads).not.toHaveBeenCalled();
  const details = root.querySelector('details');
  if (!details) {
    throw new Error('Nothing to unfold');
  }
  details.open = true;
  details.dispatchEvent(new Event('toggle'));
  await vi.waitFor(() => expect(textOf(root)).toContain('Add an account'));
  await fixture.whenStable();
  const rows = () => [...root.querySelectorAll('.account')].map(textOf);
  return { api, dialogs, reads, root, rows };
}

describe('social accounts of a profile', () => {
  it('are read once unfolded, with their followers', async () => {
    const { rows } = await unfold(FIRST_PROFILE);
    expect(rows()).toHaveLength(3);
    expect(rows()[0]).toMatch(/YouTubeFollowers 1,310 \+70 since \w+ \d+/);
    expect(rows()[1]).toMatch(/TikTokFollowers 482$/);
    expect(rows()[2]).toMatch(/Followers—Not typed yet$/);
  });

  it('are those of the profile of the row, not of the one on screen', async () => {
    const { api, reads, root, rows } = await unfold(SECOND_PROFILE);
    expect(reads).toHaveBeenCalledExactlyOnceWith(SECOND_PROFILE);
    expect(rows()).toEqual([]);
    expect(textOf(root)).toContain('No account yet.');
    await api.saveSocialAccount(SECOND_PROFILE, null, { url: LINK, name: '' });
    await vi.waitFor(() => expect(rows()).toHaveLength(1));
    await api.saveSocialAccount(FIRST_PROFILE, null, { url: LINK, name: '' });
    expect(reads).toHaveBeenCalledTimes(2);
  });

  it('are deleted once confirmed, with a word about their videos', async () => {
    const { dialogs, root, rows } = await unfold(FIRST_PROFILE);
    dialogs.confirm.mockResolvedValue(true);
    root.querySelector<HTMLElement>('[aria-label^="Delete"]')?.click();
    await vi.waitFor(() => expect(rows()).toHaveLength(2));
    expect(dialogs.confirm.mock.calls[0]?.[0].message).toContain('Its videos stay in your list');
  });
});

describe('form of a social account', () => {
  async function form() {
    const api = fakeApi({ scenario: 'two-profiles' });
    const close = vi.fn();
    TestBed.configureTestingModule({
      providers: [{ provide: DialogRef, useValue: { close } }],
    });
    const { fixture, root } = await mount(SocialAccountDialog, { memberId: SECOND_PROFILE }, api);
    const [link, , followers] = [...root.querySelectorAll('input')];
    const type = (input: HTMLInputElement | undefined, text: string) => {
      if (input) {
        input.value = text;
        input.dispatchEvent(new Event('input'));
      }
    };
    const submit = async () => {
      root.querySelector('form')?.dispatchEvent(new Event('submit', { cancelable: true }));
      await new Promise((resolve) => setTimeout(resolve, 10));
      await fixture.whenStable();
    };
    return { api, close, followers, link, root, submit, type };
  }

  it('adds the account of any profile, with its followers', async () => {
    const { api, close, followers, link, submit, type } = await form();
    type(link, LINK);
    type(followers, '1 200');
    await submit();
    await vi.waitFor(() => expect(close).toHaveBeenCalledOnce());
    const { accounts } = await api.socialOverview(SECOND_PROFILE);
    expect(accounts).toMatchObject([{ name: 'pewter.heron', followers: { value: 1_200 } }]);
  });

  it('does not add it twice when only the followers were refused', async () => {
    const { api, close, followers, link, root, submit, type } = await form();
    vi.spyOn(api, 'recordFollowers').mockRejectedValueOnce({ code: 'storage', message: '' });
    type(link, LINK);
    type(followers, '1200');
    await submit();
    await vi.waitFor(() => expect(root.querySelector('[role=alert]')).not.toBeNull());
    expect(close).not.toHaveBeenCalled();
    await submit();
    await vi.waitFor(() => expect(close).toHaveBeenCalledOnce());
    expect((await api.socialOverview(SECOND_PROFILE)).accounts).toHaveLength(1);
  });

  it('explains a short link', async () => {
    const { close, link, root, submit, type } = await form();
    type(link, 'https://vm.tiktok.com/ZMabc/');
    await submit();
    await vi.waitFor(() =>
      expect(textOf(root.querySelector('[role=alert]'))).toContain('This is a short link.'),
    );
    expect(close).not.toHaveBeenCalled();
  });
});
