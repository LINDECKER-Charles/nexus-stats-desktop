import { deferred } from '../../../testing/deferred';
import { stubDialogs } from '../../../testing/fake-dialogs';
import { mount, textOf } from '../../../testing/mount';
import { fakeApi, FIRST_PROFILE } from '../../../testing/provide-fake-api';
import { onTwoPlatforms } from '../../../testing/two-platforms';
import { buttonOf } from '../../../testing/submit';
import { VideosPage } from './videos.page';

async function render(api = fakeApi()) {
  const dialogs = stubDialogs();
  const { fixture, root } = await mount(VideosPage, {}, api);
  document.body.replaceChildren(root);
  fixture.componentInstance.ionViewWillEnter();
  await vi.waitFor(() => expect(root.querySelector('app-skeleton')).toBeNull());
  await fixture.whenStable();
  const rows = () => [...root.querySelectorAll<HTMLElement>('app-video-row')];
  const row = (title: string) => rows().find((item) => textOf(item).includes(title));
  return { api, dialogs, fixture, root, row, rows };
}

const figuresOf = (row: Element | undefined) =>
  [...(row?.querySelectorAll('app-read-figure') ?? [])].map(textOf);

describe('videos page', () => {
  afterEach(() => {
    document.body.replaceChildren();
    vi.unstubAllGlobals();
  });

  it('shows the value and the previous one, never their difference', async () => {
    const { row } = await render();
    const [views, likes] = figuresOf(row('A cosy night'));
    expect(views).toMatch(/^Views22,910 Previously [\d,]+ \(\w+ \d+\)$/);
    expect(likes).toMatch(/^Likes1,371 Previously 1,388 /);
  });

  it('says that a number is unknown instead of showing zero', async () => {
    const { row } = await render();
    expect(figuresOf(row('Building an orbital greenhouse'))[1]).toBe('Likes Unknown');
  });

  it('names no platform when there is only one', async () => {
    const { root } = await render();
    expect(root.querySelectorAll('app-video-totals section')).toHaveLength(1);
    expect(root.querySelector('app-video-totals h2')).toBeNull();
    expect(root.querySelectorAll('app-select-menu')).toHaveLength(1);
  });

  it('gives the totals of each platform apart, and how many videos are missing', async () => {
    const { api, root } = await render(onTwoPlatforms(fakeApi()));
    expect(root.querySelectorAll('app-video-totals h2')).toHaveLength(2);
    expect(root.querySelectorAll('app-select-menu')).toHaveLength(2);
    const { totals } = await api.videos(FIRST_PROFILE);
    const sections = [...root.querySelectorAll('app-video-totals section')];
    expect(sections.map((item) => item.getAttribute('aria-label'))).toEqual([
      'Totals on YouTube',
      'Totals on TikTok',
    ]);
    const likes = totals[0]?.likes.value?.toLocaleString('en') ?? '';
    expect(textOf(sections[0]?.querySelectorAll('app-stat-tile')[1])).toBe(
      `Likes ${likes} 1 video whose number is unknown`,
    );
  });

  it('only offers the platforms of this version when nothing is connected', async () => {
    const { root } = await render(fakeApi({ scenario: 'no-platform' }));
    const buttons = [...root.querySelectorAll('app-connect-channels button')].map(textOf);
    expect(buttons).toEqual(['Connect YouTube', 'Connect TikTok']);
    expect(textOf(root)).not.toMatch(/Instagram/);
    expect(root.querySelectorAll('app-youtube-links a')).toHaveLength(3);
  });

  it('says when the videos will be erased, and gives the access again', async () => {
    const { dialogs, root } = await render(fakeApi({ scenario: 'access-lost' }));
    expect(textOf(root.querySelector('.notice'))).toMatch(/will be erased on \w+ \d+, \d+/);
    buttonOf(root, 'Give the access to YouTube again').click();
    expect(dialogs.open.mock.calls[0]?.[1].inputs).toMatchObject({
      memberId: FIRST_PROFILE,
      access: { platform: 'youtube', clientKnown: true },
      channelName: 'LanternSmith Workshop',
    });
  });

  it('says why nothing is listed when the first reading failed, and tries again', async () => {
    const { root } = await render(fakeApi({ scenario: 'first-reading-failed' }));
    expect(textOf(root.querySelector('app-empty-library [role=alert]'))).toContain('No connection');
    expect(textOf(root)).not.toMatch(/No video published|last known figures/);
    const button = buttonOf(root, 'Retry');
    button.focus();
    button.click();
    await vi.waitFor(() => expect(textOf(root)).toContain('Choose the videos to follow'));
    await vi.waitFor(() =>
      expect(document.activeElement).toBe(root.querySelector('app-page-header a')),
    );
  });

  it('does not blame the platform for a video that has no figure at all', async () => {
    const api = fakeApi({ scenario: 'offline' });
    const [video] = (await api.videoLibrary(FIRST_PROFILE)).filter(({ followed }) => !followed);
    await api.followVideos(FIRST_PROFILE, [{ videoId: video?.id ?? 0, modUids: [] }]);
    const { row } = await render(api);
    const figures = row(video?.title ?? '')?.querySelectorAll('app-read-figure');
    expect([...(figures ?? [])].map(textOf)).toEqual([
      'Views No figure',
      'Likes No figure',
      'Comments No figure',
    ]);
    const unknown = row('Building an orbital greenhouse')?.querySelector('.unknown');
    expect(unknown?.getAttribute('title')).toBe('The platform does not give this number');
  });

  it('stops following a video once confirmed, and gives the focus back', async () => {
    const { api, dialogs, root, rows } = await render();
    dialogs.confirm.mockResolvedValue(true);
    const count = rows().length;
    const button = buttonOf(root, 'Stop following “');
    button.focus();
    button.click();
    await vi.waitFor(() => expect(rows()).toHaveLength(count - 1));
    expect((await api.videos(FIRST_PROFILE)).videos).toHaveLength(count - 1);
    await vi.waitFor(() =>
      expect(document.activeElement).toBe(root.querySelector('app-page-header a')),
    );
  });

  it('stops following only once when pressed twice', async () => {
    const { api, dialogs, root } = await render();
    dialogs.confirm.mockResolvedValue(true);
    const answer = deferred<undefined>();
    const unfollow = vi.spyOn(api, 'unfollowVideos').mockReturnValue(answer.promise);
    buttonOf(root, 'Stop following “').click();
    await vi.waitFor(() => expect(unfollow).toHaveBeenCalled());
    buttonOf(root, 'Stop following “').click();
    await new Promise((resolve) => setTimeout(resolve));
    expect(unfollow).toHaveBeenCalledOnce();
    expect(dialogs.confirm).toHaveBeenCalledOnce();
    answer.resolve(undefined);
  });

  it('asks the platforms only once when pressed twice', async () => {
    const { api, fixture, root } = await render();
    const answer = deferred<undefined>();
    const read = vi.spyOn(api, 'readVideos').mockReturnValue(answer.promise);
    const button = buttonOf(root, 'Update now');
    button.click();
    button.click();
    await fixture.whenStable();
    button.click();
    expect(read).toHaveBeenCalledExactlyOnceWith(FIRST_PROFILE);
    answer.resolve(undefined);
  });

  it('says that a mod is no longer public instead of leading to it', async () => {
    const { root } = await render(fakeApi({ scenario: 'edge-cases' }));
    const archived = [...root.querySelectorAll('app-video-mods li')].filter((item) =>
      textOf(item).includes('No longer public'),
    );
    expect(archived.length).toBeGreaterThan(0);
    expect(archived.every((item) => item.querySelector('a') === null)).toBe(true);
  });
});
