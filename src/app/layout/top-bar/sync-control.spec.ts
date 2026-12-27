import { TestBed } from '@angular/core/testing';

import { mount } from '../../../testing/mount';
import { fakeApi } from '../../../testing/provide-fake-api';
import type { SyncReport } from '../../core/ipc/bindings/SyncReport';
import { Toasts } from '../../shared/toast/toasts';
import { SyncControl } from './sync-control';

const NOTHING: SyncReport = {
  downloadsGained: 0,
  newEndorsements: 0,
  kudosGained: 0,
  profileViewsGained: 0,
  newMods: 0,
  alertsTriggered: 0,
};

async function messageAfter(report: SyncReport): Promise<string | undefined> {
  const api = fakeApi();
  vi.spyOn(api, 'syncNow').mockResolvedValue(report);
  const { fixture, root } = await mount(SyncControl, {}, api);
  root.querySelector('button')?.click();
  await fixture.whenStable();
  return TestBed.inject(Toasts).visible()[0]?.message;
}

describe('SyncControl', () => {
  it('tells what a synchronisation found, kudos and profile views included', async () => {
    const report = { ...NOTHING, downloadsGained: 3, kudosGained: 1, profileViewsGained: 12 };
    expect(await messageAfter(report)).toBe('3 new downloads, 1 new kudos, 12 new profile views');
  });

  it('does not announce what was withdrawn', async () => {
    expect(await messageAfter({ ...NOTHING, kudosGained: -1 })).toBe('Nothing new since last time');
  });
});
