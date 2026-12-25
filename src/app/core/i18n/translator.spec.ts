import { TestBed } from '@angular/core/testing';

import { fakeApi, provideFakeApi } from '../../../testing/provide-fake-api';
import { Formatter } from '../format/formatter';
import { SessionStore } from '../state/session.store';
import { provideI18n } from './i18n.providers';
import { LanguageService } from './language.service';
import { Translator } from './translator';

describe('active language', () => {
  beforeEach(() => {
    TestBed.configureTestingModule({ providers: [provideFakeApi(fakeApi()), provideI18n()] });
  });

  it('applies the language setting to translations and formats', async () => {
    const session = TestBed.inject(SessionStore);
    const language = TestBed.inject(LanguageService);
    const translator = TestBed.inject(Translator);
    await session.load();

    await session.updateSettings({ language: 'fr' });
    await language.init();
    expect(translator.translate('nav.settings')).toBe('Réglages');
    expect(translator.plural('units.downloads', 0)).toBe('0 téléchargement');
    expect(document.documentElement.lang).toBe('fr');

    await session.updateSettings({ language: 'en' });
    await language.init();
    expect(translator.plural('units.downloads', 2)).toBe('2 downloads');
    expect(TestBed.inject(Formatter).number(1234)).toBe('1,234');
  });

  it('inserts names as they are, even when they look like a placeholder', async () => {
    const session = TestBed.inject(SessionStore);
    const translator = TestBed.inject(Translator);
    await session.load();
    await session.updateSettings({ language: 'en' });
    await TestBed.inject(LanguageService).init();
    for (const time of ['{{time}}', '{{app.name}}', '$& $1']) {
      expect(translator.translate('sync.lastSuccess', { time })).toBe(`Updated ${time}`);
    }
  });
});
