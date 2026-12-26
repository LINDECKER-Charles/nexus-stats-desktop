import { type ComponentFixture, TestBed } from '@angular/core/testing';
import { provideRouter } from '@angular/router';
import type { MockInstance } from 'vitest';

import type { FakeNexusStatsApi } from '../../../../testing/fake-nexus-stats-api';
import { fakeApi, FIRST_PROFILE, provideFakeApi } from '../../../../testing/provide-fake-api';
import { LanguageService } from '../../../core/i18n/language.service';
import { provideI18n } from '../../../core/i18n/i18n.providers';
import { SessionStore } from '../../../core/state/session.store';
import { DailySummaryPanel } from './daily-summary-panel';

describe('DailySummaryPanel', () => {
  let request: MockInstance<FakeNexusStatsApi['dailySummary']>;
  let fixture: ComponentFixture<DailySummaryPanel>;

  beforeEach(async () => {
    const api = fakeApi();
    request = vi.spyOn(api, 'dailySummary');
    TestBed.configureTestingModule({
      providers: [provideFakeApi(api), provideI18n(), provideRouter([])],
    });
    const session = TestBed.inject(SessionStore);
    await session.load();
    await session.updateSettings({ language: 'en' });
    await TestBed.inject(LanguageService).init();
    const { today } = await api.dashboard(FIRST_PROFILE);
    fixture = TestBed.createComponent(DailySummaryPanel);
    fixture.componentRef.setInput('latest', today);
    await fixture.whenStable();
  });

  const root = (): HTMLElement => fixture.nativeElement as HTMLElement;
  const button = (label: string): HTMLButtonElement => {
    const found = root().querySelector<HTMLButtonElement>(`button[aria-label="${label}"]`);
    if (!found) {
      throw new Error(`No button "${label}"`);
    }
    return found;
  };
  const shownDay = (): string => root().querySelector('.days__current')?.textContent.trim() ?? '';

  it('starts on today, with nothing after it', () => {
    expect(shownDay()).toContain('Today');
    expect(button('Next day').getAttribute('aria-disabled')).toBe('true');
  });

  it('requests the day once, then stays quiet', async () => {
    for (let round = 0; round < 5; round++) {
      await new Promise((resolve) => setTimeout(resolve, 5));
      await fixture.whenStable();
    }
    expect(request).toHaveBeenCalledOnce();
  });

  it('browses to the previous day and back', async () => {
    button('Previous day').click();
    await fixture.whenStable();
    expect(shownDay()).toContain('Yesterday');
    expect(button('Next day').getAttribute('aria-disabled')).not.toBe('true');

    button('Next day').click();
    await fixture.whenStable();
    expect(shownDay()).toContain('Today');
  });
});
