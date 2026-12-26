import { TestBed } from '@angular/core/testing';

import { fakeApi, provideFakeApi } from '../../../testing/provide-fake-api';
import { provideI18n } from '../../core/i18n/i18n.providers';
import { LanguageService } from '../../core/i18n/language.service';
import { SessionStore } from '../../core/state/session.store';
import { NoMods } from './no-mods';

async function render(lastSuccessAt: string | null): Promise<string> {
  const api = fakeApi({ scenario: 'empty' });
  const bootstrap = await api.bootstrap();
  vi.spyOn(api, 'bootstrap').mockResolvedValue({
    ...bootstrap,
    settings: { ...bootstrap.settings, language: 'en' },
    profiles: bootstrap.profiles.map((profile) => ({
      ...profile,
      sync: { ...profile.sync, lastSuccessAt },
    })),
  });
  TestBed.configureTestingModule({ providers: [provideFakeApi(api), provideI18n()] });
  await TestBed.inject(SessionStore).load();
  await TestBed.inject(LanguageService).init();
  const fixture = TestBed.createComponent(NoMods);
  await fixture.whenStable();
  return (fixture.nativeElement as HTMLElement).textContent;
}

describe('NoMods', () => {
  it('says when the account has no public mod', async () => {
    expect(await render('2026-03-15T17:00:00Z')).toContain('No public mod');
  });

  it('does not blame the account while its mods were never read', async () => {
    expect(await render(null)).toContain('Waiting for the first synchronisation');
  });
});
