import { TestBed } from '@angular/core/testing';

import { fakeApi, provideFakeApi } from '../../../testing/provide-fake-api';
import { provideI18n } from '../../core/i18n/i18n.providers';
import { LanguageService } from '../../core/i18n/language.service';
import type { Language } from '../../core/i18n/languages';
import { Translator } from '../../core/i18n/translator';
import type { AlertTrigger } from '../../core/ipc/bindings/AlertTrigger';
import { SessionStore } from '../../core/state/session.store';
import { ruleSentence } from './rule-sentence';

async function translatorIn(language: Language): Promise<Translator> {
  TestBed.configureTestingModule({ providers: [provideFakeApi(fakeApi()), provideI18n()] });
  const session = TestBed.inject(SessionStore);
  await session.load();
  await session.updateSettings({ language });
  await TestBed.inject(LanguageService).init();
  return TestBed.inject(Translator);
}

describe('alert rule sentences', () => {
  const cases: [AlertTrigger, string | null, string, string][] = [
    [
      { type: 'newEndorsement' },
      null,
      'When a mod receives an endorsement',
      'Quand un mod reçoit un endorsement',
    ],
    [
      { type: 'dailyGain', metric: 'downloads', threshold: 50 },
      null,
      'When a mod gains at least 50 downloads in a day',
      'Quand un mod gagne au moins 50 téléchargements en un jour',
    ],
    [
      { type: 'dailyGain', metric: 'endorsements', threshold: 1 },
      'Lanterns',
      'When Lanterns gains at least 1 endorsement in a day',
      'Quand Lanterns gagne au moins 1 endorsement en un jour',
    ],
    [
      { type: 'totalReached', metric: 'downloads', value: 500 },
      'Lanterns',
      'When Lanterns reaches 500 downloads in total',
      'Quand Lanterns atteint 500 téléchargements au total',
    ],
    [
      { type: 'milestone', metric: 'downloads' },
      null,
      'When a mod passes a download milestone (10, 25, 50, 100, 250…)',
      'Quand un mod franchit un palier de téléchargements (10, 25, 50, 100, 250…)',
    ],
    [
      { type: 'videoActivity', counter: 'likes' },
      null,
      'When a video gets new likes',
      'Quand une vidéo reçoit de nouveaux «\u00a0J’aime\u00a0»',
    ],
    [
      { type: 'videoTotalReached', counter: 'views', value: 1_000 },
      'Lanterns',
      'When a video about Lanterns reaches 1,000 views in total',
      'Quand une vidéo sur Lanterns atteint 1\u202f000 vues au total',
    ],
  ];

  it('reads naturally in English', async () => {
    const translator = await translatorIn('en');
    for (const [trigger, mod, english] of cases) {
      expect(ruleSentence(translator, trigger, mod)).toBe(english);
    }
  });

  it('reads naturally in French', async () => {
    const translator = await translatorIn('fr');
    for (const [trigger, mod, , french] of cases) {
      expect(ruleSentence(translator, trigger, mod)).toBe(french);
    }
  });
});
