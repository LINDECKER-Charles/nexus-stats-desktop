import { Component, computed, inject, input } from '@angular/core';

import { Formatter } from '../../core/format/formatter';
import type { TranslationKey } from '../../core/i18n/translation-key';
import { Translator } from '../../core/i18n/translator';
import type { Analytics } from '../../core/ipc/bindings/Analytics';
import type { DayRange } from '../../core/ipc/bindings/DayRange';

type DatedNote =
  'withdrawnOn' | 'readUntil' | 'downloadsFrom' | 'downloadsSince' | 'endorsementsFrom';

/** Days on screen, and what is not known about them. */
@Component({
  selector: 'app-coverage-notes',
  template: `
    <p class="range">{{ range() }}</p>
    @if (notes().length > 0) {
      <ul class="nsd-body-sm">
        @for (note of notes(); track note) {
          <li>{{ note }}</li>
        }
      </ul>
    }
  `,
  styles: `
    :host {
      display: grid;
      gap: 4px;
      color: var(--nsd-text-subdued);
    }

    .range {
      color: var(--nsd-text-moderate);
    }
  `,
})
export class CoverageNotes {
  private readonly formatter = inject(Formatter);
  private readonly translator = inject(Translator);

  readonly analytics = input.required<Analytics>();

  protected readonly range = computed(() => {
    const { range, comparedRange, previousRange } = this.analytics();
    const isWhole = comparedRange?.last === range.last;
    return [
      this.between('analytics.range', range),
      ...(previousRange
        ? [
            this.between(
              isWhole ? 'analytics.comparedRange' : 'analytics.comparedRangeSoFar',
              previousRange,
            ),
          ]
        : []),
    ].join(' · ');
  });
  protected readonly notes = computed(() => {
    const { coverage } = this.analytics();
    const { translator } = this;
    const dated = (key: DatedNote) => {
      const day = coverage[key];
      const date = day === null ? '' : this.formatter.longDate(day);
      return date ? [translator.translate(`analytics.coverage.${key}`, { date })] : [];
    };
    const counted = (key: 'unobservedDays' | 'unreadMods') =>
      coverage[key] === 0 ? [] : [translator.plural(`analytics.coverage.${key}`, coverage[key])];
    return [
      ...dated('withdrawnOn'),
      ...dated('readUntil'),
      ...dated('downloadsFrom'),
      ...dated('downloadsSince'),
      ...counted('unobservedDays'),
      ...dated('endorsementsFrom'),
      ...(coverage.endorsementsFrom && coverage.endorsementsLoading
        ? [translator.translate('analytics.coverage.endorsementsLoading')]
        : []),
      ...counted('unreadMods'),
    ];
  });

  private between(key: TranslationKey, { first, last }: DayRange): string {
    return this.translator.translate(key, {
      first: this.formatter.longDate(first),
      last: this.formatter.longDate(last),
    });
  }
}
