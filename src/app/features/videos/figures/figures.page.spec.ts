import { TestBed } from '@angular/core/testing';

import { stubDialogs } from '../../../../testing/fake-dialogs';
import { mount, textOf } from '../../../../testing/mount';
import { fakeApi, FIRST_PROFILE } from '../../../../testing/provide-fake-api';
import { Toasts } from '../../../shared/toast/toasts';
import { FiguresPage } from './figures.page';

async function render() {
  const api = fakeApi();
  const dialogs = stubDialogs();
  const { fixture, root } = await mount(FiguresPage, {}, api);
  document.body.replaceChildren(root);
  fixture.componentInstance.ionViewWillEnter();
  await vi.waitFor(() => expect(root.querySelector('form')).not.toBeNull());
  const inputs = () => [...root.querySelectorAll<HTMLInputElement>('app-count-field input')];
  return {
    api,
    dialogs,
    fixture,
    root,
    inputs,
    videoStats: vi.spyOn(api, 'recordVideoStats'),
    modPosts: vi.spyOn(api, 'recordModPosts'),
    count: () => textOf(root.querySelector('.bar__count')),
    tab: async (index: number) => {
      root.querySelectorAll<HTMLElement>('app-tabs button')[index]?.click();
      await fixture.whenStable();
    },
    type: async (index: number, text: string) => {
      const input = inputs()[index];
      if (!input) {
        throw new Error(`No field ${index}`);
      }
      input.value = text;
      input.dispatchEvent(new Event('input'));
      await fixture.whenStable();
    },
    submit: async () => {
      root.querySelector('form')?.dispatchEvent(new Event('submit', { cancelable: true }));
      await new Promise((resolve) => setTimeout(resolve, 10));
      await fixture.whenStable();
    },
  };
}

describe('updating the figures', () => {
  afterEach(() => {
    document.body.replaceChildren();
    vi.unstubAllGlobals();
  });

  it('starts empty, with the last number and its day beside each field', async () => {
    const { api, inputs, root } = await render();
    const { videos } = await api.socialOverview(FIRST_PROFILE);
    expect(inputs()).toHaveLength(videos.length * 3);
    expect(inputs().every((input) => input.value === '')).toBe(true);
    const hints = [...root.querySelectorAll('.nsd-hint')].map(textOf);
    expect(hints[0]).toBe('Not typed yet');
    expect(hints[3]).toMatch(/^Last: 38,400 \(.+\)$/);
  });

  it('sends only what is typed, in one call for each kind', async () => {
    const { api, inputs, modPosts, submit, tab, type, videoStats } = await render();
    const [first] = (await api.socialOverview(FIRST_PROFILE)).videos;
    const [mod] = await api.mods(FIRST_PROFILE);
    await type(1, '0');
    await tab(1);
    await type(0, '1 024');
    await submit();
    expect(videoStats).toHaveBeenCalledExactlyOnceWith(FIRST_PROFILE, [
      { videoId: first?.id, counts: { views: null, likes: 0, comments: null } },
    ]);
    expect(modPosts).toHaveBeenCalledExactlyOnceWith(FIRST_PROFILE, [
      { modUid: mod?.uid, posts: 1_024 },
    ]);
    expect(inputs()[0]?.value).toBe('');
    expect(TestBed.inject(Toasts).visible()).toMatchObject([{ tone: 'success' }]);
  });

  it('makes no call for a kind left empty, nor at all when nothing is typed', async () => {
    const { modPosts, submit, type, videoStats } = await render();
    await submit();
    expect(videoStats).not.toHaveBeenCalled();
    await type(0, '12');
    await submit();
    expect(videoStats).toHaveBeenCalledOnce();
    expect(modPosts).not.toHaveBeenCalled();
  });

  it('goes to the first wrong number, even in the other tab, and sends nothing', async () => {
    const { inputs, modPosts, submit, tab, type, videoStats } = await render();
    await type(4, '12.5');
    await tab(1);
    await type(0, '30');
    await submit();
    expect(videoStats).not.toHaveBeenCalled();
    expect(modPosts).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(inputs()[4]);
    expect(inputs()[4]?.getAttribute('aria-invalid')).toBe('true');
  });

  it('keeps what could not be saved, and empties the rest', async () => {
    const { inputs, modPosts, root, submit, tab, type } = await render();
    modPosts.mockRejectedValue({ code: 'storage', message: '' });
    await type(0, '77');
    await tab(1);
    await type(2, '31');
    await submit();
    expect(inputs()[2]?.value).toBe('31');
    expect(textOf(root.querySelector('[role=alert]'))).toContain(
      'The posts of the mods were not saved.',
    );
    await tab(0);
    expect(inputs()[0]?.value).toBe('');
    expect(TestBed.inject(Toasts).visible()).toEqual([]);
  });

  it('does not lose what is typed when the data is read again', async () => {
    const { api, count, inputs, root, type } = await render();
    await type(3, '39 000');
    await api.recordVideoStats(FIRST_PROFILE, [
      { videoId: 3, counts: { views: 38_500, likes: null, comments: null } },
    ]);
    await vi.waitFor(() => expect(textOf(root)).toContain('Last: 38,500'));
    expect(inputs()[3]?.value).toBe('39 000');
    expect(count()).toBe('1 number typed');
  });

  it('asks before losing what is typed', async () => {
    const { dialogs, fixture, inputs, type } = await render();
    const { confirm } = dialogs;
    await expect(fixture.componentInstance.canLeave()).resolves.toBe(true);
    expect(confirm).not.toHaveBeenCalled();

    await type(0, '12');
    confirm.mockResolvedValueOnce(false);
    await expect(fixture.componentInstance.canLeave()).resolves.toBe(false);
    expect(inputs()[0]?.value).toBe('12');
    confirm.mockResolvedValueOnce(true);
    await expect(fixture.componentInstance.canLeave()).resolves.toBe(true);
  });

  it('leads to the posts of each mod', async () => {
    const { api, root, tab } = await render();
    const [mod] = await api.mods(FIRST_PROFILE);
    await tab(1);
    expect(root.querySelector('.subject__link')?.getAttribute('href')).toBe(
      `${mod?.url}?tab=posts`,
    );
  });
});
