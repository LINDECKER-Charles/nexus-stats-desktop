import { addDays } from '../../../app/core/format/local-day';
import type { DataChanged } from '../../../app/core/ipc/bindings/DataChanged';
import type { FakeOptions } from '../../fake-nexus-stats-api';
import { fakeApi, FIRST_PROFILE, SECOND_PROFILE } from '../../provide-fake-api';

const CLIENT = { type: 'client', clientId: 'id', clientSecret: 'secret' } as const;

function setup(options: FakeOptions = {}) {
  let now = new Date(2026, 2, 10, 15);
  const api = fakeApi({ now: () => now, ...options });
  const find = async (title: string) => {
    const video = (await api.videoLibrary(FIRST_PROFILE)).find((item) => item.title === title);
    if (!video) {
      throw new Error(`No video "${title}"`);
    }
    return video;
  };
  return { api, find, goTo: (day: number) => (now = new Date(2026, 2, day, 15)) };
}

// As for the rest of the double: the screens are only tested against what the core really does.
describe('videos and platforms of the double', () => {
  it('has a library of a few dozen videos, most of them not followed', async () => {
    const { api } = setup();
    const { channels, notFollowed, videos } = await api.videos(FIRST_PROFILE);
    const library = await api.videoLibrary(FIRST_PROFILE);
    expect(channels.map(({ platform }) => platform)).toEqual(['youtube']);
    expect(library.length).toBeGreaterThan(30);
    expect(notFollowed).toBe(library.length - videos.length);
    const days = library.map(({ publishedAt }) => publishedAt);
    expect(days).toEqual(days.toSorted().reverse());
    expect(videos.some(({ mods }) => mods.length === 0)).toBe(true);
    expect(videos.some(({ figures }) => figures.likes === null)).toBe(true);
  });

  it('suggests the mods of the description, else those of the title', async () => {
    const { find } = setup();
    const names = async (title: string) =>
      (await find(title)).suggestedMods.map(({ name }) => name);
    expect(await names('How I made EMBER LANTERN OVERHAUL')).toEqual(['Ember Lantern Overhaul']);
    expect(await names('Installing it from start to finish')).toHaveLength(1);
    expect(await names('Workshop diary, week by week')).toEqual([]);
    // Already linked.
    expect(await names('Ember Lantern Overhaul 2.4: every light, side by side')).toEqual([]);
  });

  it('follows every video, or none', async () => {
    const { api, find } = setup();
    const { id } = await find('Workshop diary, week by week');
    const [mod] = await api.mods(FIRST_PROFILE);
    for (const [wrong, code] of [
      [{ videoId: 9_999, modUids: [] }, 'invalidInput'],
      [{ videoId: 1, modUids: ['unknown'] }, 'modNotFound'],
    ] as const) {
      await expect(
        api.followVideos(FIRST_PROFILE, [
          { videoId: id, modUids: [] },
          { videoId: wrong.videoId, modUids: [...wrong.modUids] },
        ]),
      ).rejects.toMatchObject({ code });
      expect((await find('Workshop diary, week by week')).followed).toBe(false);
    }

    await api.followVideos(FIRST_PROFILE, [{ videoId: id, modUids: [mod?.uid ?? ''] }]);
    const { days, video } = await api.videoHistory(FIRST_PROFILE, id);
    expect(video.mods.map(({ uid }) => uid)).toEqual([mod?.uid]);
    expect(days).toHaveLength(1);
    expect(video.figures.views).toMatchObject({ day: '2026-03-10', previous: null });
  });

  it('erases the figures and the mods of a video that is no longer followed', async () => {
    const { api } = setup();
    const [video] = (await api.videos(FIRST_PROFILE)).videos;
    const id = video?.id ?? 0;
    await expect(api.unfollowVideos(FIRST_PROFILE, [id, 9_999])).rejects.toMatchObject({
      code: 'invalidInput',
    });
    expect((await api.videoHistory(FIRST_PROFILE, id)).days).not.toHaveLength(0);
    await api.unfollowVideos(FIRST_PROFILE, [id]);
    const after = (await api.videoLibrary(FIRST_PROFILE)).find((item) => item.id === id);
    expect(after).toMatchObject({ followed: false, mods: [], figures: { views: null } });
    await expect(api.videoHistory(FIRST_PROFILE, id)).rejects.toMatchObject({
      code: 'invalidInput',
    });
  });

  it('counts what is unknown apart, by platform', async () => {
    const { api } = setup();
    const { totals, videos } = await api.videos(FIRST_PROFILE);
    expect(totals.map(({ platform }) => platform)).toEqual(['youtube']);
    const own = videos.filter(({ platform }) => platform === 'youtube');
    const sum = own.reduce((total, { figures }) => total + (figures.likes?.value ?? 0), 0);
    expect(totals[0]).toMatchObject({ videos: own.length, likes: { value: sum, unknown: 1 } });
  });

  it('keeps the last value of each day, and the one of an earlier day', async () => {
    const { api, goTo } = setup();
    const views = async () => (await api.videoHistory(FIRST_PROFILE, 2)).video.figures.views;
    await api.readVideos(FIRST_PROFILE);
    const first = await views();
    expect(first?.day).toBe('2026-03-10');
    goTo(12);
    await api.readVideos(FIRST_PROFILE);
    await api.readVideos(FIRST_PROFILE);
    expect(await views()).toMatchObject({
      day: '2026-03-12',
      previous: { day: '2026-03-10', value: first?.value },
    });
  });

  it('gives the gains of each day some days late', async () => {
    const { api } = setup();
    const { videos } = await api.videos(FIRST_PROFILE);
    const days = async (title: string) => {
      const id = videos.find((item) => item.title.startsWith(title))?.id ?? 0;
      return (await api.videoHistory(FIRST_PROFILE, id)).days;
    };
    const former = await days('A cosy night');
    expect(former.findLast(({ gained }) => gained !== null)?.day).toBe(addDays('2026-03-10', -3));
    expect((await days('What is new')).every(({ gained }) => gained === null)).toBe(true);
  });

  it('reads nothing without an access, and forgets nothing when it is given again', async () => {
    const { api, goTo } = setup({ scenario: 'access-lost' });
    goTo(11);
    await expect(api.readVideos(FIRST_PROFILE)).rejects.toMatchObject({ code: 'platformRefused' });
    const { channels } = await api.videos(FIRST_PROFILE);
    expect(channels.map(({ lastError }) => lastError?.code)).toEqual(['platformRefused']);
    expect(channels[0]?.erasedOn).toBe('2026-03-28');
    const kept = (await api.videos(FIRST_PROFILE)).videos.length;
    const restored = await api.connectPlatform(FIRST_PROFILE, 'youtube', { type: 'knownClient' });
    expect(restored).toMatchObject({ erasedOn: null, lastError: null });
    expect((await api.videos(FIRST_PROFILE)).videos).toHaveLength(kept);
  });

  it('keeps everything after a failure of the network', async () => {
    const { api } = setup({ scenario: 'offline' });
    const before = await api.videoLibrary(FIRST_PROFILE);
    await expect(api.readVideos(FIRST_PROFILE)).rejects.toMatchObject({ code: 'network' });
    const { channels } = await api.videos(FIRST_PROFILE);
    expect(channels.map(({ erasedOn }) => erasedOn)).toEqual([null]);
    expect(await api.videoLibrary(FIRST_PROFILE)).toEqual(before);
  });

  it('connects with a client that is only asked once', async () => {
    const { api } = setup({ scenario: 'no-platform' });
    const clientKnown = async () => (await api.platformAccess())[0]?.clientKnown;
    expect(await clientKnown()).toBe(false);
    await expect(
      api.connectPlatform(FIRST_PROFILE, 'youtube', { type: 'knownClient' }),
    ).rejects.toMatchObject({ code: 'invalidInput' });
    await api.connectPlatform(FIRST_PROFILE, 'youtube', CLIENT);
    expect(await clientKnown()).toBe(true);
    const { channels, notFollowed, videos } = await api.videos(FIRST_PROFILE);
    expect(channels).toHaveLength(1);
    expect(videos).toEqual([]);
    expect(notFollowed).toBeGreaterThan(0);
  });

  it('changes nothing when the connection is cancelled or refused', async () => {
    const pending = setup({ scenario: 'no-platform', consent: 60_000 }).api;
    const answer = pending.connectPlatform(FIRST_PROFILE, 'youtube', CLIENT);
    await pending.cancelConnection();
    await expect(answer).rejects.toMatchObject({ code: 'connectionInterrupted' });
    expect((await pending.videos(FIRST_PROFILE)).channels).toEqual([]);

    const refused = setup({ scenario: 'access-refused' }).api;
    await expect(refused.connectPlatform(FIRST_PROFILE, 'youtube', CLIENT)).rejects.toMatchObject({
      code: 'platformRefused',
    });
    expect((await refused.videos(FIRST_PROFILE)).channels).toEqual([]);
  });

  it('knows nothing of a channel whose first reading failed, until the next one', async () => {
    const { api } = setup({ scenario: 'first-reading-failed' });
    const [channel] = (await api.videos(FIRST_PROFILE)).channels;
    expect(channel).toMatchObject({ lastReadAt: null, lastError: { code: 'network' } });
    expect(await api.videoLibrary(FIRST_PROFILE)).toEqual([]);
    await api.readVideos(FIRST_PROFILE);
    const { channels, notFollowed } = await api.videos(FIRST_PROFILE);
    expect(channels[0]?.lastError).toBeNull();
    expect(notFollowed).toBeGreaterThan(0);
  });

  it('follows a video without any figure when it cannot be read', async () => {
    const { api, find } = setup({ scenario: 'offline' });
    const { id } = await find('Workshop diary, week by week');
    await api.followVideos(FIRST_PROFILE, [{ videoId: id, modUids: [] }]);
    const { days, video } = await api.videoHistory(FIRST_PROFILE, id);
    expect(days).toEqual([]);
    expect(video.figures).toEqual({ views: null, likes: null, comments: null });
  });

  it('forgets a client with the last channel that uses it, in any profile', async () => {
    const { api } = setup({ scenario: 'two-profiles' });
    const clientKnown = async () => (await api.platformAccess())[0]?.clientKnown;
    await api.connectPlatform(SECOND_PROFILE, 'youtube', { type: 'knownClient' });
    await api.disconnectPlatform(FIRST_PROFILE, 'youtube');
    expect(await clientKnown()).toBe(true);
    await api.removeProfile(SECOND_PROFILE);
    expect(await clientKnown()).toBe(false);
  });

  it('erases everything read on a platform that is disconnected', async () => {
    const { api } = setup();
    await api.disconnectPlatform(FIRST_PROFILE, 'youtube');
    expect(await api.videoLibrary(FIRST_PROFILE)).toEqual([]);
    expect((await api.videos(FIRST_PROFILE)).channels).toEqual([]);
    await expect(api.disconnectPlatform(FIRST_PROFILE, 'youtube')).rejects.toMatchObject({
      code: 'notConnected',
    });
  });

  it('lists a video of two mods under both', async () => {
    const { api, find } = setup();
    const { mods, id } = await find('A cosy night in the Ashen Frontier');
    expect(mods).toHaveLength(2);
    for (const { uid } of mods) {
      const { totals, videos } = await api.modVideos(FIRST_PROFILE, uid);
      expect(videos.map((video) => video.id)).toContain(id);
      expect(totals[0]?.videos).toBe(videos.length);
    }
  });
});

describe('posts of the double', () => {
  it('knows them from the day they are typed', async () => {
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
    expect(await api.videos(FIRST_PROFILE)).toMatchObject({ channels: [], videos: [] });
    const mods = await api.mods(FIRST_PROFILE);
    expect(mods.every(({ posts }) => posts === null)).toBe(true);
  });
});
