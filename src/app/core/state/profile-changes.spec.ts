import { TestBed } from '@angular/core/testing';

import { deferred } from '../../../testing/deferred';
import {
  fakeApi,
  FIRST_PROFILE,
  provideFakeApi,
  SECOND_PROFILE,
} from '../../../testing/provide-fake-api';
import type { Profile } from '../ipc/bindings/Profile';
import type { SyncStatus } from '../ipc/bindings/SyncStatus';
import { AlertsStore } from './alerts.store';
import { SessionStore } from './session.store';
import { SyncStore } from './sync.store';

async function setup() {
  const api = fakeApi({ scenario: 'two-profiles' });
  TestBed.configureTestingModule({ providers: [provideFakeApi(api)] });
  const session = TestBed.inject(SessionStore);
  await session.load();
  return { api, session, sync: TestBed.inject(SyncStore) };
}

const flush = () => new Promise((resolve) => setTimeout(resolve, 5));

const syncing = (profiles: Profile[], running: boolean): Profile[] =>
  profiles.map((profile) => ({ ...profile, sync: { ...profile.sync, running } }));

describe('changes of profile', () => {
  it('are made one after the other, the last one winning', async () => {
    const { api, session } = await setup();
    const answer = deferred<Profile[]>();
    const second = await api.activateProfile(SECOND_PROFILE);
    const activate = vi.spyOn(api, 'activateProfile').mockReturnValueOnce(answer.promise);
    const away = session.activateProfile(SECOND_PROFILE);
    const back = session.activateProfile(FIRST_PROFILE);
    await flush();
    expect(activate).toHaveBeenCalledExactlyOnceWith(SECOND_PROFILE);

    answer.resolve(second);
    await Promise.all([away, back]);
    expect(activate.mock.calls).toEqual([[SECOND_PROFILE], [FIRST_PROFILE]]);
    expect(session.account()?.memberId).toBe(FIRST_PROFILE);
    expect((await api.profiles())[0]?.active).toBe(true);
  });

  it('go on after one that failed', async () => {
    const { api, session } = await setup();
    vi.spyOn(api, 'removeProfile').mockRejectedValue({ code: 'storage', message: '' });
    const removed = session.removeProfile(FIRST_PROFILE);
    const shown = session.activateProfile(SECOND_PROFILE);
    await expect(removed).rejects.toMatchObject({ code: 'storage' });
    await shown;
    expect(session.account()?.memberId).toBe(SECOND_PROFILE);
  });

  it('do not wait for an addition, and end on what the core shows', async () => {
    const { api, session } = await setup();
    await api.removeProfile(SECOND_PROFILE);
    const go = deferred<undefined>();
    const real = api.addProfile.bind(api);
    vi.spyOn(api, 'addProfile').mockImplementation(async (memberId) => {
      const profiles = await real(memberId);
      await go.promise;
      return profiles;
    });
    const added = session.addProfile(SECOND_PROFILE);
    await vi.waitFor(async () => expect(await api.profiles()).toHaveLength(2));
    await session.removeProfile(SECOND_PROFILE);
    expect(session.profiles()).toHaveLength(1);
    // Older than the removal.
    go.resolve(undefined);
    await added;
    expect(session.profiles()).toHaveLength(1);
    expect(session.account()?.memberId).toBe(FIRST_PROFILE);
  });

  it('ask nothing for the one that is already shown', async () => {
    const { api, session } = await setup();
    const activate = vi.spyOn(api, 'activateProfile');
    await session.activateProfile(FIRST_PROFILE);
    expect(activate).not.toHaveBeenCalled();
  });

  it('take over how the synchronisation goes each time the list is read', async () => {
    const { api, sync } = await setup();
    const profiles = await api.profiles();
    vi.spyOn(api, 'profiles').mockResolvedValue(syncing(profiles, true));
    expect(sync.running()).toBe(false);
    await api.markActivityRead(FIRST_PROFILE);
    await flush();
    expect(sync.running()).toBe(true);
  });

  it('read the list again when a synchronisation moved while it was on its way', async () => {
    const { api, session, sync } = await setup();
    const answer = deferred<Profile[]>();
    const second = await api.activateProfile(SECOND_PROFILE);
    vi.spyOn(api, 'activateProfile').mockReturnValueOnce(answer.promise);
    const profiles = vi.spyOn(api, 'profiles');
    const changed = session.activateProfile(SECOND_PROFILE);
    await flush();
    await api.syncNow(SECOND_PROFILE);
    await flush();
    answer.resolve(syncing(second, true));
    await changed;
    await flush();
    expect(sync.running()).toBe(false);
    const { length } = profiles.mock.calls;
    await flush();
    expect(profiles).toHaveBeenCalledTimes(length);
  });

  it('does not lose a failure told while the list was on its way', async () => {
    const { api, session, sync } = await setup();
    const statuses: SyncStatus[] = [];
    api.syncStatus$.subscribe(({ status }) => statuses.push(status));
    const answer = deferred<Profile[]>();
    const second = await api.activateProfile(SECOND_PROFILE);
    vi.spyOn(api, 'activateProfile').mockReturnValueOnce(answer.promise);
    const changed = session.activateProfile(SECOND_PROFILE);
    await flush();
    // Nothing but its status tells that a synchronisation failed.
    api.failNextSync({ code: 'network', message: '' });
    await expect(api.syncNow(SECOND_PROFILE)).rejects.toMatchObject({ code: 'network' });
    expect(statuses.at(-1)?.lastError).toMatchObject({ code: 'network' });
    answer.resolve(syncing(second, true));
    await changed;
    await flush();
    expect(sync.running()).toBe(false);
    expect(sync.lastError()).toMatchObject({ code: 'network' });
  });

  it('do not send an alert to the profile that came after', async () => {
    const { api, session } = await setup();
    const alerts = TestBed.inject(AlertsStore);
    const draft = { modUid: null, trigger: { type: 'newEndorsement' }, enabled: true } as const;
    const save = vi.spyOn(api, 'saveAlertRule');
    const erase = vi.spyOn(api, 'deleteAlertRule');
    await session.activateProfile(SECOND_PROFILE);
    await alerts.save(FIRST_PROFILE, 1, draft);
    await alerts.remove(FIRST_PROFILE, 1);
    expect(save).toHaveBeenCalledExactlyOnceWith(FIRST_PROFILE, 1, draft);
    expect(erase).toHaveBeenCalledExactlyOnceWith(FIRST_PROFILE, 1);
    expect(await api.alertRules(SECOND_PROFILE)).toHaveLength(4);
  });
});
