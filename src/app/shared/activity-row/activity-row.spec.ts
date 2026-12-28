import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';

import { mount, textOf } from '../../../testing/mount';
import { fakeApi, FIRST_PROFILE, provideFakeApi } from '../../../testing/provide-fake-api';
import { provideI18n } from '../../core/i18n/i18n.providers';
import { LanguageService } from '../../core/i18n/language.service';
import { Translator } from '../../core/i18n/translator';
import { ActivityRow } from './activity-row';

describe('ActivityRow', () => {
  it('announces an unread item without language-specific punctuation', async () => {
    const api = fakeApi();
    TestBed.configureTestingModule({
      providers: [provideFakeApi(api), provideI18n(), provideRouter([])],
    });
    await TestBed.inject(LanguageService).init();
    const { recentActivity } = await api.dashboard(FIRST_PROFILE);
    const fixture = TestBed.createComponent(ActivityRow);
    fixture.componentRef.setInput('item', { ...recentActivity[0], read: false });
    await fixture.whenStable();

    const announced = (fixture.nativeElement as HTMLElement).querySelector('.nsd-sr-only');
    const unread = TestBed.inject(Translator).translate('activity.unread');
    expect(announced?.textContent.trim()).toBe(`${unread},`);
  });

  it('leads to the video, and recalls the previous value without any difference', async () => {
    const api = fakeApi();
    const { items } = await api.activity(FIRST_PROFILE, 'videos', null);
    const item = items.find(({ kind }) => kind.type === 'videoAlertTriggered');
    if (!item || !('video' in item)) {
      throw new Error('No alert about a video');
    }
    const video = { ...item.video, thumbnailUrl: 'https://example.invalid/preview.jpg' };
    const { root, fixture } = await mount(ActivityRow, { item: { ...item, video } }, api);
    const image = root.querySelector('app-video-thumbnail img');
    expect(image?.getAttribute('src')).toBe(video.thumbnailUrl);
    expect(root.querySelector('[data-platform]')?.getAttribute('data-platform')).toBe(
      video.platform,
    );
    image?.dispatchEvent(new Event('error'));
    fixture.detectChanges();
    expect(root.querySelector('app-video-thumbnail app-icon')).toBeTruthy();
    expect(root.querySelector('a')?.getAttribute('href')).toBe(`/videos/${item.video.id}`);
    expect(textOf(root.querySelector('.row__note'))).toMatch(/^Previously [\d,]+ \(.+\)$/);
  });
});
