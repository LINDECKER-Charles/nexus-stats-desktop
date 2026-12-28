import { TestBed } from '@angular/core/testing';

import { stubDialogs } from '../../../../testing/fake-dialogs';
import { mount, textOf } from '../../../../testing/mount';
import { fakeApi, FIRST_PROFILE } from '../../../../testing/provide-fake-api';
import { ModVideosStore } from '../../../core/state/mod-videos.store';
import { ModVideosPanel } from './mod-videos';

async function render(mod: string) {
  const api = fakeApi();
  const uid = (await api.mods(FIRST_PROFILE)).find(({ name }) => name === mod)?.uid ?? '';
  stubDialogs();
  const { fixture, root } = await mount(ModVideosPanel, { modUid: uid }, api);
  await TestBed.inject(ModVideosStore).load(uid);
  await fixture.whenStable();
  return { api, root, uid };
}

describe('videos of a mod', () => {
  it('adds up the videos of this mod only, and names the other mods', async () => {
    const { api, root, uid } = await render('Ember Lantern Overhaul');
    const { totals, videos } = await api.modVideos(FIRST_PROFILE, uid);
    expect(videos).toHaveLength(2);
    expect(textOf(root.querySelector('app-stat-tile'))).toBe(
      `Views ${totals[0]?.views.value?.toLocaleString('en') ?? ''}`,
    );
    expect([...root.querySelectorAll('app-video-mods')].map(textOf).filter(Boolean)).toEqual([
      'Quieter Campfires',
    ]);
  });

  it('leads to the curves of each video', async () => {
    const { api, root, uid } = await render('Ember Lantern Overhaul');
    const { videos } = await api.modVideos(FIRST_PROFILE, uid);
    const links = [...root.querySelectorAll('.actions a')];
    expect(links.map((link) => link.getAttribute('href'))).toEqual(
      videos.map(({ id }) => `/videos/${String(id)}`),
    );
    expect(links[0]?.getAttribute('aria-label')).toBe(`Analyse “${videos[0]?.title ?? ''}”`);
  });

  it('says how to get a video here when there is none', async () => {
    const { root } = await render('Candlelit Interiors');
    expect(textOf(root.querySelector('app-empty-state'))).toContain('No video about this mod');
    expect(root.querySelector('a[href="/videos/add"]')).not.toBeNull();
  });
});
