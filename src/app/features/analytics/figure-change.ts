import { Component, computed, inject, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { Formatter } from '../../core/format/formatter';
import type { TranslationKey } from '../../core/i18n/translation-key';
import { Translator } from '../../core/i18n/translator';
import type { Figure } from '../../core/ipc/bindings/Figure';

export type FigureUnit = 'count' | 'average' | 'percent';

/** Evolution of a figure since the previous period or, failing that, why it cannot be told. */
@Component({
  selector: 'app-figure-change',
  imports: [TranslocoPipe],
  template: `
    @if (reason(); as key) {
      {{ key | transloco }}
    } @else {
      <span class="change" [class.is-up]="direction() > 0" [class.is-down]="direction() < 0">
        {{ change() }}
      </span>
      {{ versus() | transloco: { value: previous() } }}
    }
  `,
  styleUrl: './figure-change.scss',
})
export class FigureChange {
  private readonly formatter = inject(Formatter);
  private readonly translator = inject(Translator);

  readonly figure = input.required<Figure>();
  readonly unit = input<FigureUnit>('count');

  protected readonly reason = computed<TranslationKey | null>(() => {
    const { unknown, incomparable, change } = this.figure();
    if (unknown) {
      return `analytics.unknown.${unknown}`;
    }
    return change === null ? `analytics.incomparable.${incomparable ?? 'incomplete'}` : null;
  });
  /** The value on screen counts today, which the comparison leaves out: they may not add up. */
  protected readonly versus = computed<TranslationKey>(() => {
    const { value, compared } = this.figure();
    return value === compared ? 'analytics.versus' : 'analytics.versusSoFar';
  });
  protected readonly previous = computed(() =>
    formatFigure(this.figure().previous ?? 0, this.unit(), this.formatter),
  );
  /**
   * As precise as the text: a change too small to be written is neither up nor down. Rates are
   * subtracted, in points: a percentage of a percentage would be read as one.
   */
  private readonly rounded = computed(() => {
    const { change, changeRatio } = this.figure();
    if (this.unit() === 'percent') {
      return roundTo(2, (change ?? 0) * 100);
    }
    return changeRatio === null ? roundTo(1, change ?? 0) : roundTo(4, changeRatio);
  });
  protected readonly direction = computed(() => Math.sign(this.rounded()));
  /** A percentage when the base is worth one, a difference otherwise. */
  protected readonly change = computed(() => {
    const rounded = this.rounded();
    if (this.unit() === 'percent') {
      const value = this.formatter.gain(rounded);
      return this.translator.plural('analytics.points', rounded, { value });
    }
    return this.figure().changeRatio === null
      ? this.formatter.decimal(rounded, true)
      : this.formatter.percent(rounded, true);
  });
}

function roundTo(digits: number, value: number): number {
  return Math.round(value * 10 ** digits) / 10 ** digits;
}

export function formatFigure(value: number, unit: FigureUnit, formatter: Formatter): string {
  switch (unit) {
    case 'count':
      return formatter.number(value);
    case 'average':
      return formatter.decimal(value);
    case 'percent':
      return formatter.percent(value);
  }
}
