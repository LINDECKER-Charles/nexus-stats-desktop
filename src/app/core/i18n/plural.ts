export type PluralForm = 'one' | 'other';

/**
 * Both supported languages only need two forms. French also has `many` for millions, which reads
 * like `other`. French treats 0 as singular, English does not.
 */
export function pluralForm(count: number, locale: string): PluralForm {
  return new Intl.PluralRules(locale).select(Math.abs(count)) === 'one' ? 'one' : 'other';
}
