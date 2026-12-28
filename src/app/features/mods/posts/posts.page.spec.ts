import { TestBed } from '@angular/core/testing';

import { deferred } from '../../../../testing/deferred';
import { stubDialogs } from '../../../../testing/fake-dialogs';
import { mount, textOf } from '../../../../testing/mount';
import { fakeApi, FIRST_PROFILE } from '../../../../testing/provide-fake-api';
import { fill, submitTwice } from '../../../../testing/submit';
import { Toasts } from '../../../shared/toast/toasts';
import { PostsPage } from './posts.page';

async function render(given: Readonly<Record<string, unknown>> = {}) {
  const api = fakeApi();
  const dialogs = stubDialogs();
  const { fixture, root } = await mount(PostsPage, given, api);
  document.body.replaceChildren(root);
  fixture.componentInstance.ionViewWillEnter();
  await vi.waitFor(() => expect(root.querySelector('form')).not.toBeNull());
  const inputs = () => [...root.querySelectorAll<HTMLInputElement>('app-count-field input')];
  const type = async (index: number, text: string) => {
    fill(inputs()[index], text);
    await fixture.whenStable();
  };
  const save = vi.spyOn(api, 'recordModPosts');
  return {
    api,
    dialogs,
    fixture,
    inputs,
    root,
    save,
    type,
    submit: () => submitTwice(root, fixture),
  };
}

describe('updating the posts', () => {
  afterEach(() => {
    document.body.replaceChildren();
    vi.unstubAllGlobals();
  });

  it('starts empty, with the last number and its day beside each field', async () => {
    const { api, inputs, root } = await render();
    const mods = await api.mods(FIRST_PROFILE);
    expect(inputs()).toHaveLength(mods.length);
    expect(inputs().every((input) => input.value === '')).toBe(true);
    expect(textOf(root.querySelector('.nsd-hint'))).toMatch(/^Last: 223 \(.+\)$/);
    expect(root.querySelector('.subject__link')?.getAttribute('href')).toBe(
      `${mods[0]?.url}?tab=posts`,
    );
  });

  it('sends only what is typed, once even when submitted twice', async () => {
    const { api, inputs, save, submit, type } = await render();
    const [mod] = await api.mods(FIRST_PROFILE);
    const answer = deferred<undefined>();
    save.mockReturnValue(answer.promise);
    await submit();
    expect(save).not.toHaveBeenCalled();
    await type(0, '1 024');
    await submit();
    expect(save).toHaveBeenCalledExactlyOnceWith(FIRST_PROFILE, [
      { modUid: mod?.uid, posts: 1_024 },
    ]);
    answer.resolve(undefined);
    await vi.waitFor(() => expect(inputs()[0]?.value).toBe(''));
    expect(TestBed.inject(Toasts).visible()).toMatchObject([{ tone: 'success' }]);
  });

  it('goes to the first wrong number, and sends nothing', async () => {
    const { inputs, save, submit, type } = await render();
    await type(2, '12.5');
    await type(4, '30');
    await submit();
    expect(save).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(inputs()[2]);
    expect(inputs()[2]?.getAttribute('aria-invalid')).toBe('true');
  });

  it('keeps what could not be saved', async () => {
    const { inputs, root, save, submit, type } = await render();
    save.mockRejectedValue({ code: 'storage', message: '' });
    await type(2, '31');
    await submit();
    await vi.waitFor(() =>
      expect(textOf(root.querySelector('[role=alert]'))).toContain('The posts were not saved.'),
    );
    expect(inputs()[2]?.value).toBe('31');
  });

  it('does not lose what is typed when the data is read again', async () => {
    const { api, inputs, root, type } = await render();
    const [mod] = await api.mods(FIRST_PROFILE);
    await type(0, '390');
    await api.recordModPosts(FIRST_PROFILE, [{ modUid: mod?.uid ?? '', posts: 385 }]);
    await vi.waitFor(() => expect(textOf(root)).toContain('Last: 385'));
    expect(inputs()[0]?.value).toBe('390');
    expect(textOf(root.querySelector('.count'))).toBe('1 number typed');
  });

  it('asks before losing what is typed', async () => {
    const { dialogs, fixture, inputs, type } = await render();
    expect(fixture.componentInstance.canLeave()).toBe(true);
    await type(0, '12');
    dialogs.confirm.mockResolvedValueOnce(false);
    await expect(fixture.componentInstance.canLeave()).resolves.toBe(false);
    expect(inputs()[0]?.value).toBe('12');
    dialogs.confirm.mockResolvedValueOnce(true);
    await expect(fixture.componentInstance.canLeave()).resolves.toBe(true);
    expect(fixture.componentInstance.canLeave()).toBe(true);
  });

  it('focuses the field of the mod whose page led here', async () => {
    const [, , third] = await fakeApi().mods(FIRST_PROFILE);
    const { inputs } = await render({ mod: third?.uid });
    await vi.waitFor(() => expect(document.activeElement).toBe(inputs()[2]));
  });
});
