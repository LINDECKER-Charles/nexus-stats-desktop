import { mount, textOf } from '../../../../testing/mount';
import { VideoTotals } from './video-totals';

describe('totals of the videos', () => {
  it('does not blame the platform for videos that may not have been read', async () => {
    const nothing = { value: null, unknown: 2 };
    const { root } = await mount(VideoTotals, {
      totals: [
        { platform: 'youtube', videos: 2, views: nothing, likes: nothing, comments: nothing },
      ],
    });
    const [views] = root.querySelectorAll('app-stat-tile');
    expect(textOf(views)).toContain('This number is not known for any of these videos');
    expect(textOf(root)).not.toContain('does not give');
  });
});
