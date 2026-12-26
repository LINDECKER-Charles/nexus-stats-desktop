import type { SyncStatusChanged } from '../app/core/ipc/bindings/SyncStatusChanged';
import { fakeApi, FIRST_PROFILE, SECOND_PROFILE } from './provide-fake-api';

// It stands for the real application in every other test: it has to refuse what the core refuses.
describe('the double of the application', () => {
  it('only finds the accounts that exist', async () => {
    const api = fakeApi();
    await expect(api.findAccount('PewterHeron')).resolves.toMatchObject({
      memberId: SECOND_PROFILE,
    });
    await expect(api.findAccount('SomeoneElse')).rejects.toMatchObject({ code: 'accountNotFound' });
  });

  it('answers an addition before the first synchronisation, which may fail', async () => {
    const api = fakeApi({ scenario: 'onboarding' });
    api.failNextSync({ code: 'network', message: '' });
    const [added] = await api.addProfile(FIRST_PROFILE);
    expect(added?.sync.lastSuccessAt).toBeNull();
    expect((await api.dashboard(FIRST_PROFILE)).totals.mods).toBe(0);
    await vi.waitFor(async () => {
      const [profile] = await api.profiles();
      expect(profile?.sync).toMatchObject({ lastSuccessAt: null, lastError: { code: 'network' } });
    });

    await api.syncNow(FIRST_PROFILE);
    expect((await api.dashboard(FIRST_PROFILE)).totals.mods).toBeGreaterThan(0);
  });

  it('synchronises one profile at a time', async () => {
    const api = fakeApi({ scenario: 'two-profiles' });
    const running: string[] = [];
    api.syncStatus$.subscribe(({ memberId, status }: SyncStatusChanged) => {
      running.push(`${memberId} ${status.running ? 'starts' : 'ends'}`);
    });
    await Promise.all([api.syncNow(FIRST_PROFILE), api.syncNow(SECOND_PROFILE)]);
    expect(running).toEqual([
      `${FIRST_PROFILE} starts`,
      `${FIRST_PROFILE} ends`,
      `${SECOND_PROFILE} starts`,
      `${SECOND_PROFILE} ends`,
    ]);
  });

  it('reaches the limit, with a profile that cannot be read', async () => {
    const api = fakeApi({ scenario: 'ten-profiles' });
    const { profileLimit, profiles } = await api.bootstrap();
    expect(profiles).toHaveLength(profileLimit);
    expect(new Set(profiles.map(({ account }) => account.memberId)).size).toBe(profileLimit);
    const unreadable = profiles.filter(({ unreadActivity }) => unreadActivity === null);
    expect(unreadable).toHaveLength(1);
    const memberId = unreadable[0]?.account.memberId ?? 0;
    await expect(api.dashboard(memberId)).rejects.toMatchObject({ code: 'storage' });
    await expect(api.syncNow(memberId)).rejects.toMatchObject({ code: 'storage' });

    await api.removeProfile(memberId);
    const added = await api.addProfile(memberId);
    expect(added.at(-1)).toMatchObject({ active: true, unreadActivity: 0 });
  });
});
