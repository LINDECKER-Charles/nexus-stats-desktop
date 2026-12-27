import type { DataChanged } from '../../../app/core/ipc/bindings/DataChanged';
import type { VideoDraft } from '../../../app/core/ipc/bindings/VideoDraft';
import type { FakeOptions } from '../../fake-nexus-stats-api';
import { fakeApi, FIRST_PROFILE, SECOND_PROFILE } from '../../provide-fake-api';

const NOTHING = { views: null, likes: null, comments: null };
const draft = (url: string, changes: Partial<VideoDraft> = {}): VideoDraft => ({
  ...{ url, title: 'A video', thumbnailUrl: null, publishedOn: null, accountId: null },
  modUids: [],
  counts: NOTHING,
  ...changes,
});

function setup(options: FakeOptions = {}) {
  let now = new Date(2026, 2, 10, 15);
  const api = fakeApi({ now: () => now, ...options });
  const video = async (id: number) =>
    (await api.socialOverview(FIRST_PROFILE)).videos.find((item) => item.id === id);
  return { api, goTo: (day: number) => (now = new Date(2026, 2, day, 15)), video };
}

// As for the rest of the double: the screens are only tested against what the core really does.
describe('videos, accounts and posts of the double', () => {
  it('takes the forms of a link for one video', async () => {
    const { api } = setup();
    const { id } = await api.saveVideo(
      FIRST_PROFILE,
      null,
      draft('https://youtu.be/abcdefgh_12?t=4'),
    );
    for (const link of [
      'https://www.youtube.com/watch?v=abcdefgh_12&utm_source=x',
      'https://m.youtube.com/shorts/abcdefgh_12',
      'http://youtube.com/live/abcdefgh_12',
      ' youtu.be/abcdefgh_12 ',
    ]) {
      expect((await api.previewVideo(FIRST_PROFILE, link)).known?.id, link).toBe(id);
      await expect(api.saveVideo(FIRST_PROFILE, null, draft(link))).rejects.toMatchObject({
        code: 'alreadyExists',
      });
    }
  });

  it.each([
    ['https://vm.tiktok.com/ZM8abc/', 'shortLink'],
    ['https://vt.tiktok.com/ZM8abc/', 'shortLink'],
    ['https://vimeo.com/42', 'unsupportedLink'],
    ['https://www.youtube.com/@LanternSmith', 'unsupportedLink'],
    ['https://www.youtube.com/watch?v=tooshort', 'unsupportedLink'],
    ['ftp://www.youtube.com/watch?v=abcdefgh_12', 'unsupportedLink'],
    ['a video', 'unsupportedLink'],
  ])('refuses %s', async (link, code) => {
    const { api } = setup();
    await expect(api.previewVideo(FIRST_PROFILE, link)).rejects.toMatchObject({ code });
    await expect(api.saveVideo(FIRST_PROFILE, null, draft(link))).rejects.toMatchObject({ code });
  });

  it('accepts the address without an author that short links of TikTok lead to', async () => {
    const link = 'https://www.tiktok.com/@/video/42';
    expect((await setup().api.previewVideo(FIRST_PROFILE, `${link}?_r=1`)).url).toBe(link);
  });

  it('only finds the titles of YouTube, when online', async () => {
    const youtube = 'https://youtu.be/abcdefgh_12';
    const tiktok = 'https://www.tiktok.com/@someone/video/42';
    const online = setup().api;
    expect((await online.previewVideo(FIRST_PROFILE, youtube)).title).not.toBeNull();
    expect((await online.previewVideo(FIRST_PROFILE, tiktok)).title).toBeNull();
    const offline = setup({ scenario: 'offline' }).api;
    expect(await offline.previewVideo(FIRST_PROFILE, youtube)).toMatchObject({
      platform: 'youtube',
      title: null,
      thumbnailUrl: null,
    });
  });

  it('counts gains between days, and replaces what was typed the same day', async () => {
    const { api, goTo, video } = setup();
    const { id } = await api.saveVideo(FIRST_PROFILE, null, draft('https://youtu.be/abcdefgh_12'));
    const type = (counts: Partial<typeof NOTHING | Record<string, number>>) =>
      api.recordVideoStats(FIRST_PROFILE, [{ videoId: id, counts: { ...NOTHING, ...counts } }]);
    await type({});
    expect((await video(id))?.figures).toEqual(NOTHING);
    await type({ views: 100, likes: 10 });
    await type({ views: 120 });
    expect((await video(id))?.figures).toEqual({
      views: { day: '2026-03-10', value: 120, gain: null },
      likes: { day: '2026-03-10', value: 10, gain: null },
      comments: null,
    });

    goTo(14);
    await type({ views: 90 });
    expect((await video(id))?.figures).toMatchObject({
      views: { value: 90, gain: { amount: -30, since: '2026-03-10' } },
      likes: { value: 10, gain: null },
    });
  });

  it('records all the figures or none', async () => {
    const { api, video } = setup();
    const before = await video(1);
    await expect(
      api.recordVideoStats(FIRST_PROFILE, [
        { videoId: 1, counts: { ...NOTHING, views: 1 } },
        { videoId: 2, counts: { ...NOTHING, views: -1 } },
      ]),
    ).rejects.toMatchObject({ code: 'invalidInput' });
    expect(await video(1)).toEqual(before);
  });

  it('counts a video of two mods once in the total of the profile', async () => {
    const { api } = setup();
    const [first, second] = await api.mods(FIRST_PROFILE);
    const before = await api.socialOverview(FIRST_PROFILE);
    const modUids = [first?.uid ?? '', second?.uid ?? ''];
    const counts = { ...NOTHING, views: 1_000 };
    await api.saveVideo(
      FIRST_PROFILE,
      null,
      draft('https://youtu.be/abcdefgh_12', { modUids, counts }),
    );
    const { totals } = await api.socialOverview(FIRST_PROFILE);
    expect(totals.views.value).toBe((before.totals.views.value ?? 0) + 1_000);
    expect(totals.likes.unknown).toBe(before.totals.likes.unknown + 1);
    for (const uid of modUids) {
      const { videos } = await api.modVideos(FIRST_PROFILE, uid);
      expect(videos.some(({ video }) => video.url.endsWith('=abcdefgh_12'))).toBe(true);
    }
  });

  it('keeps the videos of an account that is deleted', async () => {
    const { api } = setup();
    const [account] = (await api.socialOverview(FIRST_PROFILE)).accounts;
    const link = { url: 'https://youtube.com/@lanternsmithworkshop/videos', name: '' };
    const added = await api.saveSocialAccount(FIRST_PROFILE, null, link);
    expect(added.name).toBe('@lanternsmithworkshop');
    await expect(api.saveSocialAccount(FIRST_PROFILE, null, link)).rejects.toMatchObject({
      code: 'alreadyExists',
    });
    const before = await api.socialOverview(FIRST_PROFILE);
    await api.deleteSocialAccount(FIRST_PROFILE, account?.id ?? 0);
    const after = await api.socialOverview(FIRST_PROFILE);
    expect(after.accounts).toHaveLength(before.accounts.length - 1);
    expect(after.videos).toHaveLength(before.videos.length);
    expect(after.videos.some((video) => video.accountId === account?.id)).toBe(false);
  });

  it('knows the posts of a mod from the day they are typed', async () => {
    const { api, goTo } = setup({ scenario: 'two-profiles' });
    const [mod] = await api.mods(SECOND_PROFILE);
    const modUid = mod?.uid ?? '';
    expect(mod?.posts).toBeNull();
    expect((await api.dailySummary(SECOND_PROFILE, '2026-03-10')).posts).toBeNull();
    const events: DataChanged[] = [];
    api.dataChanged$.subscribe((event) => events.push(event));
    await api.recordModPosts(SECOND_PROFILE, [{ modUid, posts: 12 }]);
    goTo(14);
    await api.recordModPosts(SECOND_PROFILE, [{ modUid, posts: 15 }]);

    const gain = { amount: 3, since: '2026-03-10' };
    const { overview, postsHistory } = await api.modDetail(SECOND_PROFILE, modUid);
    expect(overview.posts).toEqual({ day: '2026-03-14', value: 15, gain });
    expect(postsHistory.at(-1)).toEqual({ day: '2026-03-14', gain });
    expect(postsHistory.slice(0, -1).every((point) => point.gain === null)).toBe(true);
    const summary = await api.dailySummary(SECOND_PROFILE, '2026-03-14');
    expect(summary.posts).toEqual({ total: { value: 15, unknown: 2 }, gain });
    expect((await api.dailySummary(SECOND_PROFILE, '2026-03-12')).posts).toEqual({
      total: { value: 12, unknown: 2 },
      gain: null,
    });
    expect(events).toEqual([{ memberId: SECOND_PROFILE }, { memberId: SECOND_PROFILE }]);
  });

  it('starts empty for a profile that was just added', async () => {
    const { api } = setup({ scenario: 'onboarding' });
    await api.addProfile(FIRST_PROFILE);
    await vi.waitFor(async () => expect(await api.mods(FIRST_PROFILE)).not.toHaveLength(0));
    expect(await api.socialOverview(FIRST_PROFILE)).toMatchObject({ accounts: [], videos: [] });
    const mods = await api.mods(FIRST_PROFILE);
    expect(mods.every(({ posts }) => posts === null)).toBe(true);
  });
});
