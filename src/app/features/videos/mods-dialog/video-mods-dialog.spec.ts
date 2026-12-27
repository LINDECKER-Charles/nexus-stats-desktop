import { TestBed } from '@angular/core/testing';

import { deferred } from '../../../../testing/deferred';
import { mount, textOf } from '../../../../testing/mount';
import { fakeApi, FIRST_PROFILE, provideFakeApi } from '../../../../testing/provide-fake-api';
import { buttonOf } from '../../../../testing/submit';
import { provideI18n } from '../../../core/i18n/i18n.providers';
import { DialogRef } from '../../../shared/dialog/dialog-ref';
import { VideoModsDialog } from './video-mods-dialog';

const close = vi.fn<(result?: unknown) => void>();

async function render() {
  const api = fakeApi();
  const { videos } = await api.videos(FIRST_PROFILE);
  const video = videos.find(({ title }) => title.startsWith('A cosy night'));
  if (!video) {
    throw new Error('No video');
  }
  TestBed.configureTestingModule({
    providers: [provideFakeApi(api), provideI18n(), { provide: DialogRef, useValue: { close } }],
  });
  const { fixture, root } = await mount(VideoModsDialog, { memberId: FIRST_PROFILE, video }, api);
  await vi.waitFor(() => expect(root.querySelectorAll('.check').length).toBeGreaterThan(2));
  return { api, fixture, root, video, follow: vi.spyOn(api, 'followVideos') };
}

describe('mods of a video', () => {
  beforeEach(() => {
    close.mockClear();
  });

  it('starts from those linked, and replaces them only once', async () => {
    const { fixture, follow, root, video } = await render();
    const answer = deferred<undefined>();
    follow.mockReturnValue(answer.promise);
    const boxes = [...root.querySelectorAll<HTMLInputElement>('.check')];
    expect(boxes.filter((box) => box.checked)).toHaveLength(2);
    boxes[0]?.click();
    await fixture.whenStable();
    buttonOf(root, 'Save').click();
    buttonOf(root, 'Save').click();
    expect(follow).toHaveBeenCalledExactlyOnceWith(FIRST_PROFILE, [
      { videoId: video.id, modUids: [video.mods.map(({ uid }) => uid)[1]] },
    ]);
    answer.resolve(undefined);
    await vi.waitFor(() => expect(close).toHaveBeenCalledExactlyOnceWith(true));
  });

  it('stays open with the reason when saving fails', async () => {
    const { follow, root } = await render();
    follow.mockRejectedValue({ code: 'storage', message: '' });
    buttonOf(root, 'Save').click();
    await vi.waitFor(() => expect(textOf(root.querySelector('[role=alert]'))).not.toBe(''));
    expect(close).not.toHaveBeenCalled();
  });
});
