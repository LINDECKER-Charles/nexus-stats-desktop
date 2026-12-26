import { TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';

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
});
