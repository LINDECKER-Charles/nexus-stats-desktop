import { mount, textOf } from '../../../../testing/mount';
import { fakeApi, FIRST_PROFILE } from '../../../../testing/provide-fake-api';
import type { DailySummary } from '../../../core/ipc/bindings/DailySummary';
import type { PlatformDay } from '../../../core/ipc/bindings/PlatformDay';
import { POSTS_SHOWN } from '../../../core/state/posts-shown';
import { DailySummaryView } from './daily-summary-view';

const api = fakeApi({ now: () => new Date(2026, 2, 10, 15) });

const total = (value: number | null, unknown = 0) => ({ value, unknown });

function youtube(changes: Partial<PlatformDay> = {}): PlatformDay {
  return {
    platform: 'youtube',
    videos: 3,
    readOn: '2026-03-10',
    previousOn: '2026-03-09',
    views: { total: total(3_100), previous: total(3_000), gained: null },
    likes: { total: total(120, 1), previous: total(118), gained: null },
    comments: { total: total(null, 3), previous: null, gained: null },
    followers: {
      value: 1_342,
      day: '2026-03-10',
      previous: { value: 1_310, day: '2026-03-03' },
    },
    ...changes,
  };
}

async function show(changes: Partial<DailySummary>, postsShown = false) {
  const { today } = await api.dashboard(FIRST_PROFILE);
  const summary = { ...today, ...changes };
  const providers = [{ provide: POSTS_SHOWN, useValue: postsShown }];
  const { root, fixture } = await mount(DailySummaryView, { summary }, api, providers);
  if (changes.platforms?.length) {
    root.querySelectorAll<HTMLButtonElement>('app-tabs button')[1]?.click();
    await fixture.whenStable();
  }
  const bands = [...root.querySelectorAll('app-summary-band')];
  // Each line apart: the template leaves no space between them.
  const lines = (element: Element) => [...element.children].map(textOf).join(' ');
  const cells = (band: number) => [...(bands[band]?.querySelectorAll('.cell') ?? [])].map(lines);
  const captions = (band: number) =>
    [...(bands[band]?.querySelectorAll('.captions > *') ?? [])].map(textOf);
  const names = bands.map((band) => lines(band.querySelector('.brand__text') ?? band));
  const fold = root.querySelector('app-videos-band details');
  const views = [...root.querySelectorAll('app-videos-band .view')].map(textOf);
  return { root, bands, names, cells, captions, fold, views };
}

function tiktok(changes: Partial<PlatformDay> = {}): PlatformDay {
  return {
    ...youtube(),
    platform: 'tiktok',
    videos: 2,
    views: { total: total(250), previous: total(240), gained: null },
    ...changes,
  };
}

describe('DailySummaryView', () => {
  it('separates Nexus Mods from the collapsible platform history', async () => {
    const { names, fold } = await show({ platforms: [youtube(), tiktok()] });
    expect(names).toEqual(['YouTube 3 followed videos', 'TikTok 2 followed videos']);
    expect(fold?.hasAttribute('open')).toBe(false);
  });

  it('folds the views of each platform on one line, never added together', async () => {
    const { views, fold } = await show({ platforms: [youtube(), tiktok()] });
    expect(views).toEqual(['YouTube Views 3,100', 'TikTok Views 250']);
    expect(textOf(fold?.querySelector('summary') ?? document.body)).not.toContain('3,350');
  });

  it('folds what it cannot add up', async () => {
    const { views } = await show({
      platforms: [youtube({ readOn: null }), tiktok({ videos: 0 })],
    });
    expect(views).toEqual([
      expect.stringMatching(/^YouTube Views —\w/),
      'TikTok 0 followed videos',
    ]);
  });

  it('has no band of videos without a connected platform', async () => {
    const { bands, fold } = await show({ platforms: [] });
    expect(bands).toHaveLength(1);
    expect(fold).toBeNull();
  });

  it('compares the kudos and the profile views with the day before', async () => {
    const { cells, captions } = await show({
      accountGains: { kudos: 2, profileViews: 35, since: null },
      previousAccountGains: { kudos: 0, profileViews: 40, since: null },
    });
    expect(cells(0)[2]).toBe('Kudos 2 +2');
    expect(cells(0)[3]).toMatch(/^Profile views 35 [-−]5$/);
    expect(captions(0)).toEqual(['Compared with the previous day']);
  });

  it('says since when they are counted', async () => {
    const { cells, captions } = await show({
      accountGains: { kudos: 2, profileViews: 35, since: '2026-03-04' },
      previousAccountGains: null,
    });
    expect(cells(0)[2]).toBe('Kudos 2');
    expect(captions(0)).toContain(
      'Kudos and profile views counted since March 4, 2026: the app did not run in between.',
    );
  });

  it('does not take the first day for one that was missed', async () => {
    const { today } = await api.dashboard(FIRST_PROFILE);
    const { cells } = await show({ accountGains: null, firstDay: today.day });
    expect(cells(0)[3]).toMatch(/^Profile views —\w/);
    expect(cells(0)[3]).not.toContain('Not observed');
  });

  it('has no posts while they are hidden', async () => {
    const posts = { total: total(512), gain: { amount: 9, since: '2026-03-03' } };
    const { cells, captions } = await show({ posts });
    expect(cells(0).map((cell) => cell.split(' ')[0])).not.toContain('Posts');
    expect(captions(0).join(' ')).not.toContain('Posts');
  });

  it('shows where to type the posts before any number', async () => {
    const { bands, cells } = await show({ posts: null }, true);
    expect(cells(0)[4]).toBe('Posts —Not typed yet Type the posts');
    const link = bands[0]?.querySelector('.cell__link');
    expect(link?.getAttribute('href')).toBe('/mods/posts');
  });

  it('gives the posts gained, their total and the mods left out', async () => {
    const { cells, captions } = await show(
      {
        posts: { total: total(512, 1), gain: { amount: 9, since: '2026-03-03' } },
      },
      true,
    );
    expect(cells(0)[4]).toBe('Posts 9 512 in total 1 mod without a number Type the posts');
    expect(captions(0)).toContain(
      'Posts counted since March 3, 2026, the day of the number they are compared with.',
    );
  });

  it('shows no gain of posts rather than none gained', async () => {
    const { cells } = await show({ posts: { total: total(512), gain: null } }, true);
    expect(cells(0)[4]).toBe('Posts —No gain typed that day 512 in total Type the posts');
  });

  it('gives the totals of a platform next to those of the day before, never a difference', async () => {
    const { cells, captions } = await show({ platforms: [youtube()] });
    expect(cells(0)).toEqual([
      'Views 3,100 Day before: 3,000',
      'Likes 120 Day before: 118 1 video whose number is unknown',
      'Comments —This number is not known for any of these videos',
      'Followers 1,342 Mar 3: 1,310',
    ]);
    expect(captions(0)).toEqual([]);
  });

  it('says which videos the figure of the day before leaves out', async () => {
    const views = { total: total(3_000), previous: total(1_000, 1), gained: null };
    const { cells } = await show({ platforms: [youtube({ views })] });
    expect(cells(0)[0]).toBe('Views 3,000 Day before: 1,000 1 video not in the earlier figure');
  });

  it('says once for the band the videos that every earlier figure leaves out', async () => {
    const { cells, captions } = await show({
      platforms: [
        youtube({
          views: { total: total(3_000), previous: total(1_000, 1), gained: null },
          likes: { total: total(120), previous: total(40, 1), gained: null },
          comments: { total: total(30), previous: total(10, 1), gained: null },
        }),
      ],
    });
    expect(cells(0)[0]).toBe('Views 3,000 Day before: 1,000');
    expect(captions(0)[0]).toBe('1 video is not in the earlier figures');
  });

  it('adds the gains that the platform gives', async () => {
    const views = { total: total(3_100), previous: total(3_000), gained: 96 };
    const { cells, captions } = await show({ platforms: [youtube({ views })] });
    expect(cells(0)[0]).toBe(
      'Views 3,100 Day before: 3,000 +96 that day, according to the platform',
    );
    expect(captions(0)).toEqual([]);
  });

  it('says when the videos were last read', async () => {
    const { captions } = await show({ platforms: [youtube({ readOn: '2026-03-07' })] });
    expect(captions(0)).toEqual(['Latest figures read on March 7, 2026.']);
  });

  it('says when the videos were not read yet', async () => {
    const { captions } = await show({ platforms: [youtube({ readOn: null })] });
    expect(captions(0)).toEqual(['Videos not read yet.']);
  });

  it('leads to the videos to add when none is followed', async () => {
    const { bands, cells, captions } = await show({ platforms: [youtube({ videos: 0 })] });
    expect(cells(0)).toEqual([]);
    expect(captions(0)).toEqual(['No video followed yet.', 'Add videos']);
    expect(bands[0]?.querySelector('a')?.getAttribute('href')).toBe('/videos/add');
  });
});

describe('Daily video switch', () => {
  const mod = (uid: string) => ({
    uid,
    name: uid,
    url: '',
    gameName: 'Game',
    thumbnailUrl: null,
    adultContent: false,
  });
  const item: DailySummary['videos'][number] = {
    video: { id: 1, title: 'Shared video', platform: 'youtube', url: '', thumbnailUrl: null },
    mods: [mod('Alpha'), mod('Beta')],
    publishedOn: '2026-03-01',
    periods: [1, 7, 30].map((days) => ({
      days,
      gained: { views: 7 * days, likes: null, comments: 0 },
      partial: { views: false, likes: false, comments: false },
      observed: true,
    })),
    readOn: '2026-03-09',
    totals: { views: 100, likes: null, comments: 0 },
    gained: { views: 7, likes: null, comments: null },
  };
  async function switchToVideos(videos: DailySummary['videos']) {
    const { today } = await api.dashboard(FIRST_PROFILE);
    const summary = { ...today, videos, platforms: videos.length ? [youtube({ videos: 1 })] : [] };
    const { root, fixture } = await mount(DailySummaryView, { summary }, api, [
      { provide: POSTS_SHOWN, useValue: false },
    ]);
    const toggle = root.querySelectorAll<HTMLButtonElement>('app-tabs button')[1];
    toggle?.click();
    await fixture.whenStable();
    expect(toggle?.getAttribute('aria-pressed')).toBe('true');
    return { root, fixture };
  }

  it('shows a lazy thumbnail for each mod link and keeps other images when one fails', async () => {
    const video = { ...item.video, thumbnailUrl: 'https://i.ytimg.com/vi/example/hqdefault.jpg' };
    const { root, fixture } = await switchToVideos([{ ...item, video }]);
    const pictures = root.querySelectorAll('a.clip app-video-thumbnail img');
    expect(pictures).toHaveLength(2);
    expect(root.querySelectorAll('a.clip [data-platform="youtube"]')).toHaveLength(2);
    for (const picture of pictures) {
      expect(picture.getAttribute('src')).toBe(video.thumbnailUrl);
      expect(picture.getAttribute('loading')).toBe('lazy');
      expect(picture.getAttribute('alt')).toBe('');
    }
    pictures[0]?.dispatchEvent(new Event('error'));
    fixture.detectChanges();
    expect(root.querySelectorAll('a.clip app-video-thumbnail img')).toHaveLength(1);
    expect(root.querySelectorAll('a.clip app-video-thumbnail.fallback app-icon')).toHaveLength(1);
    expect(textOf(root.querySelector('a.clip'))).toContain('Shared video');
    expect(textOf(root.querySelector('a.clip'))).toContain('+7');
  });

  it('tries the YouTube HQ variant once when a larger thumbnail fails', async () => {
    const preview = 'https://i.ytimg.com/vi/abcdefghijk/';
    const video = { ...item.video, thumbnailUrl: preview + 'maxresdefault.jpg' };
    const { root, fixture } = await switchToVideos([{ ...item, video, mods: [] }]);
    const image = () => root.querySelector('a.clip app-video-thumbnail img');
    image()?.dispatchEvent(new Event('error'));
    fixture.detectChanges();
    expect(image()?.getAttribute('src')).toBe(preview + 'hqdefault.jpg');
    image()?.dispatchEvent(new Event('error'));
    fixture.detectChanges();
    expect(image()).toBeNull();
    expect(root.querySelector('a.clip app-video-thumbnail.fallback app-icon')).toBeTruthy();
  });

  it('does not rewrite URLs with query strings', async () => {
    const video = {
      ...item.video,
      thumbnailUrl: 'https://i.ytimg.com/vi/abcdefghijk/default.jpg?v=1',
    };
    const { root, fixture } = await switchToVideos([{ ...item, video, mods: [] }]);
    root.querySelector('a.clip app-video-thumbnail img')?.dispatchEvent(new Event('error'));
    fixture.detectChanges();
    expect(root.querySelector('a.clip app-video-thumbnail img')).toBeNull();
  });

  it('falls back to the platform icon for an unlinked video with no picture', async () => {
    const video = { ...item.video, platform: 'tiktok' as const };
    const { root } = await switchToVideos([{ ...item, video, mods: [] }]);
    expect(root.querySelector('a.clip app-video-thumbnail img')).toBeNull();
    expect(root.querySelector('a.clip app-video-thumbnail app-icon')).toBeTruthy();
    expect(textOf(root.querySelector('app-video-mod-row .brand'))).toContain('TikTok');
    expect(textOf(root.querySelector('a.clip'))).toContain('Shared video');
  });

  it('counts shared videos once in the platform band and lists every link', async () => {
    const { root } = await switchToVideos([item]);
    expect(root.querySelectorAll('app-summary-band')).toHaveLength(1);
    expect(
      [...root.querySelectorAll('app-video-mod-row .names .nsd-semibold')].map(textOf),
    ).toEqual(['Alpha', 'Beta']);
    expect(root.querySelectorAll('a.clip')).toHaveLength(2);
    expect(textOf(root.querySelector('a.clip'))).toContain('+7');
    expect(root.querySelectorAll('a.clip dd.total')).toHaveLength(6);
    expect(root.querySelectorAll('.overview app-video-metrics')).toHaveLength(1);
    expect(textOf(root.querySelector('.overview .change'))).toContain('+7');
  });
  it('switches periods in the overview, mod and expanded publication together', async () => {
    const { root, fixture } = await switchToVideos([item]);
    const toggle = root.querySelector<HTMLElement>('app-video-mod-row summary');
    expect(toggle?.closest('details')?.open).toBe(false);
    toggle?.click();
    expect(toggle?.closest('details')?.open).toBe(true);
    for (const [index, expected] of [
      [1, '+49'],
      [2, '+210'],
      [0, '+7'],
    ] as const) {
      root.querySelectorAll<HTMLButtonElement>('.period button')[index]?.click();
      await fixture.whenStable();
      for (const row of ['.overview', 'app-video-mod-row summary', '.clip']) {
        expect(textOf(root.querySelector(row + ' .change'))).toContain(expected);
        expect(textOf(root.querySelector(row + ' .total'))).toContain('100');
      }
    }
  });
  it('filters a mod by platform and lets a second click restore both sources', async () => {
    const post = {
      ...item,
      video: { ...item.video, id: 2, platform: 'tiktok' as const },
      mods: [mod('Alpha')],
    };
    const { root, fixture } = await switchToVideos([item, post]);
    const button = [...root.querySelectorAll<HTMLButtonElement>('.overview .brand')].find((el) =>
      textOf(el).includes('TikTok'),
    );
    expect(root.querySelectorAll('app-video-mod-row summary .platform')).toHaveLength(3);
    button?.click();
    await fixture.whenStable();
    expect(button?.getAttribute('aria-pressed')).toBe('true');
    expect(root.querySelectorAll('app-video-mod-row')).toHaveLength(1);
    expect(root.querySelector('a.clip')?.getAttribute('href')).toBe('/videos/2');
    button?.click();
    await fixture.whenStable();
    expect(root.querySelectorAll('app-video-mod-row summary .platform')).toHaveLength(3);
  });
  it('keeps unlinked videos and handles an empty library', async () => {
    const { root } = await switchToVideos([{ ...item, mods: [] }]);
    expect(textOf(root.querySelector('app-video-mod-row .names .nsd-semibold'))).toBe(
      'No mod linked',
    );
  });
  it('shows an empty state without any followed video', async () => {
    expect(textOf((await switchToVideos([])).root)).toContain('No video followed yet.');
  });
});
