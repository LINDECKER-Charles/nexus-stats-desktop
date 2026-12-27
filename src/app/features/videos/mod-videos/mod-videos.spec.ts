import { TestBed } from '@angular/core/testing';

import { stubDialogs } from '../../../../testing/fake-dialogs';
import { mount, textOf } from '../../../../testing/mount';
import { fakeApi, FIRST_PROFILE } from '../../../../testing/provide-fake-api';
import { ModVideosStore } from '../../../core/state/mod-videos.store';
import { ModVideosPanel } from './mod-videos';

async function render(position: number) {
  const api = fakeApi();
  const uid = (await api.mods(FIRST_PROFILE))[position]?.uid ?? '';
  const dialogs = stubDialogs();
  const { fixture, root } = await mount(ModVideosPanel, { modUid: uid }, api);
  await TestBed.inject(ModVideosStore).load(uid);
  await fixture.whenStable();
  return { api, dialogs, root, uid };
}

async function positionOf(mod: string): Promise<number> {
  return (await fakeApi().mods(FIRST_PROFILE)).findIndex(({ name }) => name === mod);
}

describe('videos of a mod', () => {
  it('gives their totals, and counts those without figures', async () => {
    const { root } = await render(await positionOf('Hollow Bestiary'));
    const tiles = [...root.querySelectorAll('app-stat-tile')].map(textOf);
    expect(tiles).toEqual(['Views—Not typed yet', 'Likes—Not typed yet', 'Comments—Not typed yet']);
    expect(textOf(root.querySelector('.missing--all'))).toBe('1 video without figures');
  });

  it('adds up the videos of this mod only, and names the other mods', async () => {
    const { api, root, uid } = await render(await positionOf('Ember Lantern Overhaul'));
    const { totals, videos } = await api.modVideos(FIRST_PROFILE, uid);
    expect(videos).toHaveLength(3);
    expect(textOf(root.querySelector('app-stat-tile'))).toBe(
      `Views ${totals.views.value?.toLocaleString('en')}`,
    );
    expect([...root.querySelectorAll('.mods')].map(textOf)).toEqual(['Quieter Campfires']);
  });

  it('lists the past numbers, latest first, with a dash for those not typed', async () => {
    const { root } = await render(await positionOf('Orbital Greenhouse'));
    const rows = [...root.querySelectorAll('app-video-readings tbody tr')].map((row) =>
      [...row.querySelectorAll('td')].map(textOf),
    );
    expect(rows).toEqual([
      ['5,230', '—Not typed yet', '37'],
      ['4,870', '288', '36'],
    ]);
  });

  it('opens the form with this mod already chosen', async () => {
    const { dialogs, root, uid } = await render(0);
    root.querySelector<HTMLElement>('.panel__header button')?.click();
    expect(dialogs.open.mock.calls[0]?.[1].inputs).toEqual({
      memberId: FIRST_PROFILE,
      video: null,
      modUid: uid,
    });
  });
});
