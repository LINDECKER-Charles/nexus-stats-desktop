import { inject, Pipe, type PipeTransform } from '@angular/core';

import type { PluralKey } from './translation-key';
import { Translator } from './translator';

/** `{{ count | plural: 'units.downloads' }}` gives `1 234 téléchargements`. */
@Pipe({ name: 'plural', pure: false })
export class PluralPipe implements PipeTransform {
  private readonly translator = inject(Translator);

  transform(count: number, key: PluralKey): string {
    return this.translator.plural(key, count);
  }
}
