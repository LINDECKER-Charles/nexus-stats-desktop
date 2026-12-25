import type { LanguagePreference } from '../ipc/bindings/LanguagePreference';

export type Language = Exclude<LanguagePreference, 'system'>;

export const LANGUAGES: readonly Language[] = ['en', 'fr'];
export const DEFAULT_LANGUAGE: Language = 'en';

const DEFAULT_LOCALES: Record<Language, string> = { en: 'en-US', fr: 'fr-FR' };

function primaryTag(locale: string): string {
  return locale.toLowerCase().split('-', 1)[0] ?? '';
}

/** @param systemLocales preferred first, as `navigator.languages`. */
export function resolveLanguage(
  preference: LanguagePreference,
  systemLocales: readonly string[],
): Language {
  if (preference !== 'system') {
    return preference;
  }
  for (const locale of systemLocales) {
    const match = LANGUAGES.find((language) => language === primaryTag(locale));
    if (match) {
      return match;
    }
  }
  return DEFAULT_LANGUAGE;
}

/** Keeps the regional habits of the system (`en-GB`, `fr-CA`) when they share the language. */
export function resolveLocale(language: Language, systemLocales: readonly string[]): string {
  const regional = systemLocales.find((locale) => primaryTag(locale) === language);
  return regional?.includes('-') ? regional : DEFAULT_LOCALES[language];
}
