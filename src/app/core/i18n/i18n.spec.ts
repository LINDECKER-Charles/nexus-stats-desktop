import { ERROR_CODES } from '../ipc/ipc-error';
import en from './en.json';
import fr from './fr.json';
import { resolveLanguage, resolveLocale } from './languages';
import { pluralForm } from './plural';

function entries(node: object, prefix = ''): [string, string][] {
  return Object.entries(node).flatMap(([key, value]) =>
    typeof value === 'string'
      ? [[`${prefix}${key}`, value]]
      : entries(value as object, `${prefix}${key}.`),
  );
}

const parameters = (text: string) => [...text.matchAll(/{{(\w+)}}/g)].map((m) => m[1]).sort();

describe('translations', () => {
  const english = new Map(entries(en));
  const french = new Map(entries(fr));

  it('has the same keys in both languages', () => {
    expect([...french.keys()]).toEqual([...english.keys()]);
  });

  it('uses the same parameters in both languages', () => {
    for (const [key, value] of english) {
      expect(parameters(french.get(key) ?? ''), key).toEqual(parameters(value));
    }
  });

  // `SinglePassTranspiler` fills nothing else: the rest would reach the screen as is.
  it('only uses flat placeholders', () => {
    for (const [key, value] of [...english, ...french]) {
      expect(value.replace(/{{\w+}}/g, ''), key).not.toMatch(/[{}]/);
    }
  });

  it('leaves nothing empty', () => {
    for (const [key, value] of [...english, ...french]) {
      expect(value.trim(), key).not.toBe('');
    }
  });

  it('translates every error code', () => {
    for (const code of ERROR_CODES) {
      expect(english.has(`errors.${code}.title`), code).toBe(true);
      expect(english.has(`errors.${code}.message`), code).toBe(true);
    }
  });
});

describe('plural forms', () => {
  it('follows each language for zero and one', () => {
    expect(pluralForm(0, 'fr-FR')).toBe('one');
    expect(pluralForm(1, 'fr-FR')).toBe('one');
    expect(pluralForm(2, 'fr-FR')).toBe('other');
    expect(pluralForm(0, 'en-US')).toBe('other');
    expect(pluralForm(1, 'en-US')).toBe('one');
  });

  it('treats French millions as a plural', () => {
    expect(pluralForm(1_000_000, 'fr-FR')).toBe('other');
  });
});

describe('language choice', () => {
  it('follows the setting, then the system, then English', () => {
    expect(resolveLanguage('fr', ['en-US'])).toBe('fr');
    expect(resolveLanguage('system', ['de-DE', 'fr-CA'])).toBe('fr');
    expect(resolveLanguage('system', ['de-DE'])).toBe('en');
  });

  it('keeps the regional variant of the system', () => {
    expect(resolveLocale('en', ['fr-FR', 'en-GB'])).toBe('en-GB');
    expect(resolveLocale('fr', ['en-US'])).toBe('fr-FR');
  });
});
