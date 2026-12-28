import { TestBed } from '@angular/core/testing';
import { NavController } from '@ionic/angular';

import { stubDialogs } from '../../../../testing/fake-dialogs';
import { mount, textOf } from '../../../../testing/mount';
import { fakeApi, FIRST_PROFILE } from '../../../../testing/provide-fake-api';
import { buttonOf } from '../../../../testing/submit';
import { VideoPage } from './video.page';

async function render(title: string, api = fakeApi()) {
  const id = (await api.videos(FIRST_PROFILE)).videos.find((video) =>
    video.title.startsWith(title),
  )?.id;
  const dialogs = stubDialogs();
  const { fixture, root } = await mount(VideoPage, { id: id ?? 9_999 }, api);
  fixture.componentInstance.ionViewWillEnter();
  await vi.waitFor(() => expect(root.querySelector('app-skeleton')).toBeNull());
  await fixture.whenStable();
  return { api, dialogs, root };
}

const chartsOf = (root: HTMLElement) =>
  [...root.querySelectorAll('app-video-chart')].map((chart) => textOf(chart.querySelector('h2')));

describe('page of a video', () => {
  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it('plots the gains that YouTube gives, without any total', async () => {
    const { root } = await render('Ember Lantern Overhaul 2.4');
    expect(chartsOf(root)).toEqual([
      'Views gained each day',
      'Likes gained each day',
      'Comments gained each day',
    ]);
    expect(textOf(root)).not.toContain('Total over the period');
  });

  it('plots the values themselves when there is no gain, until YouTube gives them', async () => {
    const { root } = await render('What is new');
    expect(chartsOf(root)[0]).toBe('Views at the end of each day');
    expect(textOf(root.querySelector('app-video-chart'))).toContain(
      'YouTube gives the gains of each day two or three days later',
    );
  });

  it('says what is unknown, in the counters and in the charts', async () => {
    const { root } = await render('Building an orbital greenhouse');
    expect(textOf(root.querySelectorAll('.tiles app-stat-tile')[1])).toContain('Unknown');
    expect(textOf(root.querySelectorAll('app-video-chart')[1])).toContain('No figure to show yet');
  });

  it('does not blame the platform before the first reading', async () => {
    const api = fakeApi({ scenario: 'offline' });
    const [video] = (await api.videoLibrary(FIRST_PROFILE)).filter(({ followed }) => !followed);
    await api.followVideos(FIRST_PROFILE, [{ videoId: video?.id ?? 0, modUids: [] }]);
    const { root } = await render(video?.title ?? '', api);
    expect(textOf(root.querySelector('.tiles app-stat-tile'))).toContain('Not read yet, or');
    expect(textOf(root)).not.toContain('does not give this number');
  });

  it('leads back to the list when the video is not followed', async () => {
    const { root } = await render('Not a video');
    expect(root.querySelector('app-error-state')).not.toBeNull();
    expect(root.querySelector('a[href="/videos"]')).not.toBeNull();
  });

  it('goes back once the video is no longer followed', async () => {
    const { dialogs, root } = await render('Map markers');
    const back = vi.spyOn(TestBed.inject(NavController), 'navigateBack').mockResolvedValue(true);
    dialogs.confirm.mockResolvedValue(true);
    buttonOf(root, 'Stop following').click();
    await vi.waitFor(() => expect(back).toHaveBeenCalledExactlyOnceWith('/videos'));
  });
});
