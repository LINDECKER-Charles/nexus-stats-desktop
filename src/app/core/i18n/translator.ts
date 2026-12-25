import { inject, Injectable } from '@angular/core';
import { TranslocoService } from '@jsverse/transloco';

import { Formatter } from '../format/formatter';
import { LanguageService } from './language.service';
import { pluralForm } from './plural';
import type { PluralKey, TranslationKey } from './translation-key';

export type TranslationParams = Readonly<Record<string, string | number>>;

/** Typed translations for code; reading them in a `computed` follows language changes. */
@Injectable({ providedIn: 'root' })
export class Translator {
  private readonly transloco = inject(TranslocoService);
  private readonly language = inject(LanguageService);
  private readonly formatter = inject(Formatter);

  translate(key: TranslationKey, params?: TranslationParams): string {
    return this.transloco.translate(key, { ...params }, this.language.language());
  }

  /** `{{count}}` receives the formatted number. */
  plural(key: PluralKey, count: number, params?: TranslationParams): string {
    const form = pluralForm(count, this.language.locale());
    return this.transloco.translate(
      `${key}.${form}`,
      { ...params, count: this.formatter.number(count) },
      this.language.language(),
    );
  }
}
