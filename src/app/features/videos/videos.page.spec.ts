import { stubDialogs } from '../../../testing/fake-dialogs';
import { mount, textOf } from '../../../testing/mount';
import { fakeApi, FIRST_PROFILE } from '../../../testing/provide-fake-api';
import { filterVideos, modsOf, platformsOf } from './video-filter';
import { VideosPage } from './videos.page';

async function render(api = fakeApi()) {
  const dialogs = stubDialogs();
  const { fixture, root } = await mount(VideosPage, {}, api);
  document.body.replaceChildren(root);
  fixture.componentInstance.ionViewWillEnter();
  await vi.waitFor(() => expect(root.querySelector('app-skeleton')).toBeNull());
  await fixture.whenStable();
  const rows = () => [...root.querySelectorAll<HTMLElement>('app-video-row')];
  return { api, dialogs, root, rows };
}

const figuresOf = (row: Element | undefined) =>
  [...(row?.querySelectorAll('app-typed-figure') ?? [])].map(textOf);

describe('videos page', () => {
  afterEach(() => {
    document.body.replaceChildren();
    vi.unstubAllGlobals();
  });

  it('shows gains with their day, a drop, and no gain for a first number', async () => {
    const { rows } = await render();
    const row = (title: string) => rows().find((item) => textOf(item).includes(title));
    expect(figuresOf(row('Lighting a whole valley'))).toEqual([
      'Views 38,400',
      'Likes 3,905',
      'Comments 47',
    ]);
    const [views, likes] = figuresOf(row('A cosy night'));
    expect(views).toMatch(/^Views 22,910 \+1,150 since \w+ \d+/);
    expect(likes).toMatch(/^Likes 1,371 -17 since/);
    expect(figuresOf(row('What is new'))[0]).toBe('Views—Not typed yet');
  });

  it('takes the totals from the core, and tells how many videos are missing', async () => {
    const { api, root } = await render();
    const { totals } = await api.socialOverview(FIRST_PROFILE);
    const [views] = [...root.querySelectorAll('app-video-totals app-stat-tile')].map(textOf);
    expect(views).toBe(
      `Views ${totals.views.value?.toLocaleString('en')} ${totals.views.unknown} videos without this number`,
    );
  });

  it('says that a mod is no longer public instead of leading to it', async () => {
    const { root } = await render(fakeApi({ scenario: 'edge-cases' }));
    const archived = [...root.querySelectorAll('.mods li')].filter((item) =>
      textOf(item).includes('No longer public'),
    );
    expect(archived.length).toBeGreaterThan(0);
    expect(archived.every((item) => item.querySelector('a') === null)).toBe(true);
  });

  it('deletes a video once confirmed, and gives the focus back', async () => {
    const { api, dialogs, root, rows } = await render();
    dialogs.confirm.mockResolvedValue(true);
    const count = rows().length;
    const button = rows()[0]?.querySelector<HTMLElement>('[aria-label^="Delete"]');
    button?.focus();
    button?.click();
    await vi.waitFor(() => expect(rows()).toHaveLength(count - 1));
    expect(dialogs.confirm.mock.calls[0]?.[0].message).toContain('every figure typed for it');
    expect((await api.socialOverview(FIRST_PROFILE)).videos).toHaveLength(count - 1);
    await vi.waitFor(() =>
      expect(document.activeElement).toBe(root.querySelector('app-page-header button')),
    );
  });

  it('filters by mod and by platform', async () => {
    const { videos } = await fakeApi().socialOverview(FIRST_PROFILE);
    expect(platformsOf(videos)).toEqual(['youtube', 'tiktok', 'instagram']);
    const names = modsOf(videos).map((mod) => mod.name);
    expect(names).toEqual([...new Set(names)].sort());
    const ember = modsOf(videos).find((mod) => mod.name.startsWith('Ember'))?.uid ?? '';
    expect(filterVideos(videos, ember, null)).toHaveLength(3);
    expect(filterVideos(videos, ember, 'tiktok')).toHaveLength(1);
    expect(filterVideos(videos, null, null)).toEqual(videos);
  });
});
