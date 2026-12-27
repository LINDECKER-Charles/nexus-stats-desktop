import { TestBed } from '@angular/core/testing';
import { NavController } from '@ionic/angular';

import { deferred } from '../../../../testing/deferred';
import { stubDialogs } from '../../../../testing/fake-dialogs';
import { mount, textOf } from '../../../../testing/mount';
import { fakeApi, FIRST_PROFILE } from '../../../../testing/provide-fake-api';
import { buttonOf, fill } from '../../../../testing/submit';
import { AddVideosPage } from './add-videos.page';
import { ModsMenu } from './mods-menu';

async function render(api = fakeApi()) {
  const dialogs = stubDialogs();
  const { fixture, root } = await mount(AddVideosPage, {}, api);
  document.body.replaceChildren(root);
  const back = vi.spyOn(TestBed.inject(NavController), 'navigateBack').mockResolvedValue(true);
  fixture.componentInstance.ionViewWillEnter();
  await vi.waitFor(() => expect(root.querySelector('app-skeleton')).toBeNull());
  await fixture.whenStable();
  const boxes = () => [...root.querySelectorAll<HTMLInputElement>('app-pick-list li input')];
  const lines = () => [...root.querySelectorAll<HTMLElement>('app-picked-lines li')];
  const click = async (element: HTMLElement | null | undefined, init: MouseEventInit = {}) => {
    element?.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, ...init }));
    await fixture.whenStable();
  };
  const follow = vi.spyOn(api, 'followVideos');
  return { api, back, boxes, click, dialogs, fixture, follow, lines, root };
}

type Rendered = Awaited<ReturnType<typeof render>>;

const pickAll = ({ click, root }: Rendered) =>
  click(root.querySelector<HTMLElement>('app-pick-list .all input'));

const picked = ({ boxes }: Rendered) => boxes().filter((box) => box.checked).length;

describe('adding videos', () => {
  afterEach(() => {
    document.body.replaceChildren();
    vi.unstubAllGlobals();
  });

  it('offers what is not followed yet, and picks all that the search leaves', async () => {
    const page = await render();
    const { api, boxes, fixture, lines, root } = page;
    const { notFollowed } = await api.videos(FIRST_PROFILE);
    expect(boxes()).toHaveLength(notFollowed);
    fill(root.querySelector<HTMLInputElement>('app-search-field input') ?? undefined, 'campfires');
    await fixture.whenStable();
    const found = boxes().length;
    expect(found).toBeLessThan(notFollowed);
    await pickAll(page);
    expect(lines()).toHaveLength(found);
    expect(textOf(root.querySelector('.count'))).toContain(`${found} videos picked`);
    await pickAll(page);
    expect(lines()).toHaveLength(0);
  });

  it('picks everything in between with Shift, and moves with the arrows', async () => {
    const page = await render();
    const { boxes, click } = page;
    await click(boxes()[1]);
    await click(boxes()[4], { shiftKey: true });
    expect(picked(page)).toBe(4);
    boxes()[4]?.focus();
    boxes()[4]?.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true }));
    expect(document.activeElement).toBe(boxes()[5]);
  });

  it('gives one mod to every ticked line, and leaves the others as they are', async () => {
    const page = await render();
    const { api, boxes, click, fixture, follow, lines, root } = page;
    const uid = (await api.mods(FIRST_PROFILE)).at(-1)?.uid ?? '';
    for (const index of [0, 1, 2]) {
      await click(boxes()[index]);
    }
    await click(lines()[0]?.querySelector('input'));
    await click(lines()[1]?.querySelector('input'));
    // The first one is above the lines.
    const [bulk] = fixture.debugElement
      .queryAll((node) => node.componentInstance instanceof ModsMenu)
      .map((node) => node.componentInstance as ModsMenu);
    bulk?.selected.set(new Set([...bulk.selected(), uid]));
    await fixture.whenStable();
    buttonOf(root, 'Follow 3 videos').click();
    const [, links = []] = follow.mock.calls[0] ?? [];
    expect(links.map(({ modUids }) => modUids.includes(uid))).toEqual([true, true, false]);
  });

  it('marks what is suggested, and counts the videos without a mod', async () => {
    const page = await render();
    await pickAll(page);
    const { click, lines, root } = page;
    expect(textOf(lines()[0]?.querySelector('.mod'))).toContain('Suggested');
    const before = lines().filter((line) => line.querySelector('.mod') === null).length;
    expect(textOf(root.querySelector('.count'))).toContain(`${before} without a mod`);
    await click(lines()[0]?.querySelector<HTMLElement>('.mod__remove'));
    expect(textOf(root.querySelector('.count'))).toContain(`${before + 1} without a mod`);
  });

  it('follows only once when pressed twice, then goes back without asking', async () => {
    const page = await render();
    const { back, fixture, follow, root } = page;
    await pickAll(page);
    const answer = deferred<undefined>();
    follow.mockReturnValue(answer.promise);
    const button = buttonOf(root, 'Follow ');
    button.click();
    button.click();
    await fixture.whenStable();
    button.click();
    expect(follow).toHaveBeenCalledOnce();
    answer.resolve(undefined);
    await vi.waitFor(() => expect(back).toHaveBeenCalledExactlyOnceWith('/videos'));
    expect(fixture.componentInstance.canLeave()).toBe(true);
  });

  it('keeps everything when nothing could be saved', async () => {
    const page = await render();
    const { back, follow, lines, root } = page;
    await pickAll(page);
    const count = lines().length;
    follow.mockRejectedValue({ code: 'storage', message: '' });
    buttonOf(root, 'Follow ').click();
    await vi.waitFor(() =>
      expect(textOf(root.querySelector('[role=alert]'))).toContain('Nothing was saved.'),
    );
    expect(lines()).toHaveLength(count);
    expect(back).not.toHaveBeenCalled();
  });

  it('asks before losing what is picked', async () => {
    const page = await render();
    const { dialogs, fixture, lines } = page;
    expect(fixture.componentInstance.canLeave()).toBe(true);
    await pickAll(page);
    const count = lines().length;
    dialogs.confirm.mockResolvedValueOnce(false);
    await expect(fixture.componentInstance.canLeave()).resolves.toBe(false);
    expect(lines()).toHaveLength(count);
    dialogs.confirm.mockResolvedValueOnce(true);
    await expect(fixture.componentInstance.canLeave()).resolves.toBe(true);
  });

  it('says why nothing is listed when the first reading failed, and tries again', async () => {
    const { boxes, root } = await render(fakeApi({ scenario: 'first-reading-failed' }));
    expect(textOf(root.querySelector('app-empty-library'))).toMatch(/^No connection.+Back$/);
    expect(textOf(root)).not.toContain('No video published');
    buttonOf(root, 'Retry').click();
    await vi.waitFor(() => expect(boxes().length).toBeGreaterThan(0));
  });

  it('says that nothing is published once the channel was read', async () => {
    const api = fakeApi();
    vi.spyOn(api, 'videoLibrary').mockResolvedValue([]);
    const { root } = await render(api);
    expect(textOf(root.querySelector('app-empty-library'))).toContain('No video published yet');
    expect(root.querySelector('app-empty-library button')).toBeNull();
  });

  it('says that the platforms could not be read, and tries again', async () => {
    const api = fakeApi({ scenario: 'no-platform' });
    vi.spyOn(api, 'platformAccess').mockRejectedValueOnce({ code: 'storage', message: '' });
    const { root } = await render(api);
    expect(textOf(root.querySelector('app-error-state'))).toContain('Storage error');
    buttonOf(root, 'Retry').click();
    await vi.waitFor(() => expect(textOf(root)).toContain('Connect YouTube'));
  });

  it('starts with a channel when there is none', async () => {
    const { root } = await render(fakeApi({ scenario: 'no-platform' }));
    expect(root.querySelector('app-connect-channels')).not.toBeNull();
  });
});
