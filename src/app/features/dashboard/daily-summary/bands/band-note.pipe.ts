import { inject, Pipe, type PipeTransform } from '@angular/core';

import { Formatter } from '../../../../core/format/formatter';
import { Translator } from '../../../../core/i18n/translator';
import type { BandNote } from './band';

/** Impure, like the other formatting pipes: a change of language is picked up at once. */
@Pipe({ name: 'bandNote', pure: false })
export class BandNotePipe implements PipeTransform {
  private readonly translator = inject(Translator);
  private readonly formatter = inject(Formatter);

  transform(note: BandNote): string {
    const { translator, formatter } = this;
    switch (note.kind) {
      case 'text':
        return translator.translate(note.key);
      case 'count':
        return translator.plural(note.key, note.count);
      case 'total':
        return translator.translate('summary.postsTotal', { total: formatter.number(note.value) });
      case 'previous': {
        const value = formatter.number(note.value);
        return note.eve
          ? translator.translate('summary.eve', { value })
          : translator.translate('summary.earlier', { value, date: formatter.nearDate(note.day) });
      }
      case 'gained':
        return translator.translate('summary.gainedThatDay', { value: formatter.gain(note.value) });
      case 'since':
        return translator.translate(note.key, { date: formatter.longDate(note.day) });
    }
  }
}
