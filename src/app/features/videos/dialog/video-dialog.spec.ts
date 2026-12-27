import { TestBed } from '@angular/core/testing';

import { deferred } from '../../../../testing/deferred';
import type { FakeOptions } from '../../../../testing/fake-nexus-stats-api';
import { textOf } from '../../../../testing/mount';
import { fakeApi, FIRST_PROFILE, provideFakeApi } from '../../../../testing/provide-fake-api';
import { provideI18n } from '../../../core/i18n/i18n.providers';
import { LanguageService } from '../../../core/i18n/language.service';
import type { Video } from '../../../core/ipc/bindings/Video';
import type { VideoPreview } from '../../../core/ipc/bindings/VideoPreview';
import { SessionStore } from '../../../core/state/session.store';
import { DialogRef } from '../../../shared/dialog/dialog-ref';
import { VideoDialog } from './video-dialog';

const NEW_LINK = 'https://youtu.be/abcdefgh_12';
const NEW_URL = 'https://www.youtube.com/watch?v=abcdefgh_12';
const close = vi.fn<(result?: unknown) => void>();

async function render(inputs: { video?: Video; modUid?: string } = {}, options: FakeOptions = {}) {
  const api = fakeApi(options);
  TestBed.configureTestingModule({
    providers: [provideFakeApi(api), provideI18n(), { provide: DialogRef, useValue: { close } }],
  });
  await TestBed.inject(SessionStore).load();
  await TestBed.inject(LanguageService).init();
  const fixture = TestBed.createComponent(VideoDialog);
  fixture.componentRef.setInput('memberId', FIRST_PROFILE);
  fixture.componentRef.setInput('video', inputs.video ?? null);
  fixture.componentRef.setInput('modUid', inputs.modUid ?? null);
  const dialog = fixture.nativeElement as HTMLElement;
  document.body.replaceChildren(dialog);
  await vi.waitFor(() => expect(dialog.querySelector('app-mods-checklist')).not.toBeNull());

  const field = (label: string) => {
    const owner = [...dialog.querySelectorAll('label')].find((item) =>
      textOf(item).startsWith(label),
    );
    const input = owner?.querySelector('input') ?? dialog.querySelector(`#${owner?.htmlFor ?? ''}`);
    if (!(input instanceof HTMLInputElement)) {
      throw new Error(`No field "${label}"`);
    }
    return input;
  };
  return {
    api,
    dialog,
    field,
    fixture,
    save: vi.spyOn(api, 'saveVideo'),
    alerts: () => [...dialog.querySelectorAll('[role=alert]')].map(textOf),
    type: async (label: string, text: string) => {
      const input = field(label);
      input.value = text;
      input.dispatchEvent(new Event('input'));
      input.dispatchEvent(new Event('blur'));
      await fixture.whenStable();
    },
    submit: async () => {
      dialog.querySelector('form')?.dispatchEvent(new Event('submit', { cancelable: true }));
      await fixture.whenStable();
    },
  };
}

async function sample(): Promise<Video> {
  const { videos } = await fakeApi().socialOverview(FIRST_PROFILE);
  const video = videos.find((item) => item.mods.length === 2);
  if (!video) {
    throw new Error('No video of two mods');
  }
  return video;
}

describe('video dialog', () => {
  beforeEach(() => {
    close.mockClear();
  });
  afterEach(() => {
    document.body.replaceChildren();
  });

  it('adds the video of a link, with the title found and the mod it was opened from', async () => {
    const [mod] = await fakeApi().mods(FIRST_PROFILE);
    const { dialog, field, save, submit, type } = await render({ modUid: mod?.uid ?? '' });
    const [first] = dialog.querySelectorAll('app-mods-checklist label');
    expect(textOf(first)).toContain(mod?.name ?? '');
    expect(first?.querySelector('input')?.checked).toBe(true);
    await type('Link', NEW_LINK);
    await vi.waitFor(() => expect(field('Title').value).toBe('Lantern workshop abcdefgh_12'));
    await type('Views', '12 500');
    await submit();
    await vi.waitFor(() => expect(close).toHaveBeenCalledExactlyOnceWith(true));
    expect(save).toHaveBeenCalledExactlyOnceWith(
      FIRST_PROFILE,
      null,
      expect.objectContaining({
        url: NEW_LINK,
        title: 'Lantern workshop abcdefgh_12',
        modUids: [mod?.uid],
        counts: { views: 12_500, likes: null, comments: null },
      }),
    );
  });

  it('is saved with a title typed by hand when offline', async () => {
    const { dialog, field, save, submit, type } = await render({}, { scenario: 'offline' });
    await type('Link', NEW_LINK);
    await vi.waitFor(() => expect(textOf(dialog)).toContain('Its title could not be found'));
    expect(field('Title').value).toBe('');
    await type('Title', 'My video');
    await submit();
    await vi.waitFor(() => expect(close).toHaveBeenCalledOnce());
    expect(save.mock.calls[0]?.[2]).toMatchObject({ title: 'My video', thumbnailUrl: null });
  });

  it('waits neither for the title nor writes over the one typed', async () => {
    const { api, field, save, submit, type } = await render();
    const answer = deferred<VideoPreview>();
    vi.spyOn(api, 'previewVideo').mockReturnValue(answer.promise);
    await type('Link', NEW_LINK);
    await type('Title', 'Mine');
    const found = { platform: 'youtube', url: NEW_URL, thumbnailUrl: null, known: null } as const;
    const written = deferred<Video>();
    save.mockReturnValue(written.promise);
    await submit();
    expect(save).toHaveBeenCalledOnce();
    answer.resolve({ ...found, title: 'Theirs' });
    await new Promise((resolve) => setTimeout(resolve, 5));
    expect(field('Title').value).toBe('Mine');
  });

  it('ignores a late answer about a former link', async () => {
    const { api, field, type } = await render();
    const late = deferred<VideoPreview>();
    vi.spyOn(api, 'previewVideo').mockReturnValueOnce(late.promise);
    await type('Link', 'https://youtu.be/former_link');
    await type('Link', NEW_LINK);
    await vi.waitFor(() => expect(field('Title').value).toBe('Lantern workshop abcdefgh_12'));
    late.resolve({ platform: 'youtube', url: '', title: 'Late', thumbnailUrl: null, known: null });
    await new Promise((resolve) => setTimeout(resolve, 5));
    expect(field('Title').value).toBe('Lantern workshop abcdefgh_12');
  });

  it.each([
    ['https://vm.tiktok.com/ZMabc/', 'This is a short link.'],
    ['https://www.nexusmods.com/', 'This link does not lead to'],
  ])('explains what is wrong with %s, and sends nothing', async (link, message) => {
    const { alerts, field, save, submit, type } = await render();
    await type('Link', link);
    await vi.waitFor(() => expect(alerts()[0]).toContain(message));
    await type('Title', 'Anything');
    await submit();
    expect(save).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(field('Link'));
  });

  it('offers to edit a video already recorded, with its mods and the one shown', async () => {
    const video = await sample();
    const mods = await fakeApi().mods(FIRST_PROFILE);
    const other = mods.find((mod) => !video.mods.some(({ uid }) => uid === mod.uid));
    const { dialog, field, fixture, save, submit, type } = await render({
      modUid: other?.uid ?? '',
    });
    await type('Link', video.url);
    const known = () => dialog.querySelector<HTMLElement>('.known button');
    await vi.waitFor(() => expect(known()).not.toBeNull());
    await submit();
    expect(save).not.toHaveBeenCalled();

    known()?.click();
    await fixture.whenStable();
    expect(textOf(dialog.querySelector('h2'))).toBe('Edit the video');
    expect(field('Link').readOnly).toBe(true);
    expect(field('Title').value).toBe(video.title);
    await submit();
    await vi.waitFor(() => expect(close).toHaveBeenCalledOnce());
    const [, id, draft] = save.mock.calls[0] ?? [];
    expect(id).toBe(video.id);
    expect(draft?.modUids).toEqual([...video.mods.map(({ uid }) => uid), other?.uid]);
  });

  it('finds the video again when it turns out to be recorded while saving', async () => {
    const video = await sample();
    const { api, dialog, submit, type } = await render();
    vi.spyOn(api, 'previewVideo').mockRejectedValueOnce({ code: 'network', message: '' });
    await type('Link', video.url);
    await type('Title', 'Again');
    await submit();
    await vi.waitFor(() => expect(dialog.querySelector('.known')).not.toBeNull());
    expect(close).not.toHaveBeenCalled();
  });

  it('keeps the account and the mods of a video that is only renamed', async () => {
    const video = await sample();
    const { save, submit, type } = await render({ video });
    await type('Title', 'Renamed');
    await submit();
    await vi.waitFor(() => expect(close).toHaveBeenCalledOnce());
    expect(save.mock.calls[0]).toEqual([
      FIRST_PROFILE,
      video.id,
      {
        url: video.url,
        title: 'Renamed',
        thumbnailUrl: video.thumbnailUrl,
        publishedOn: video.publishedOn,
        accountId: video.accountId,
        modUids: video.mods.map((mod) => mod.uid),
        counts: { views: null, likes: null, comments: null },
      },
    ]);
  });

  it('refuses a number it cannot read and a day to come', async () => {
    const { alerts, save, submit, type } = await render();
    await type('Link', NEW_LINK);
    await type('Title', 'Mine');
    await type('Views', '1,2k');
    await type('Publication day', '2999-01-01');
    await submit();
    expect(save).not.toHaveBeenCalled();
    expect(alerts()).toEqual([
      'Choose a complete day, not in the future.',
      'Enter a whole number, such as 12500.',
    ]);
  });
});
