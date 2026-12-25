import { Injectable } from '@angular/core';
import type { Translation, TranslocoLoader } from '@jsverse/transloco';

import { DEFAULT_LANGUAGE, type Language } from './languages';

const FILES: Record<Language, () => Promise<{ default: Translation }>> = {
  en: () => import('./en.json'),
  fr: () => import('./fr.json'),
};

function isLanguage(value: string): value is Language {
  return Object.hasOwn(FILES, value);
}

/** Translations are bundled as lazy chunks: no HTTP client, and it works offline. */
@Injectable({ providedIn: 'root' })
export class TranslationLoader implements TranslocoLoader {
  async getTranslation(language: string): Promise<Translation> {
    const file = await FILES[isLanguage(language) ? language : DEFAULT_LANGUAGE]();
    return file.default;
  }
}
