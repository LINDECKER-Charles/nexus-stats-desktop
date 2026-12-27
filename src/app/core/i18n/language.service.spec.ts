import { TestBed } from '@angular/core/testing';

import { fakeApi, provideFakeApi } from '../../../testing/provide-fake-api';
import { provideI18n } from './i18n.providers';
import { LanguageService } from './language.service';

describe('LanguageService', () => {
  it('ends quietly when the application is closed while a language loads', async () => {
    TestBed.configureTestingModule({ providers: [provideFakeApi(fakeApi()), provideI18n()] });
    const loading = TestBed.inject(LanguageService).init();
    TestBed.resetTestingModule();
    await expect(loading).resolves.toBeUndefined();
  });
});
