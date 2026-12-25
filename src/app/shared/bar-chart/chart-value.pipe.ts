import { inject, Pipe, type PipeTransform } from '@angular/core';

import { Formatter } from '../../core/format/formatter';
import { Translator } from '../../core/i18n/translator';
import type { ChartPoint, ChartUnit } from './chart-point';

/** Value of a point in words, the same in the chart, its tooltip and its table. */
@Pipe({ name: 'chartValue', pure: false })
export class ChartValuePipe implements PipeTransform {
  private readonly formatter = inject(Formatter);
  private readonly translator = inject(Translator);

  transform({ value, estimated, unknown }: ChartPoint, unit: ChartUnit = 'count'): string {
    if (value === null) {
      return unknown ?? this.translator.translate('common.notObserved');
    }
    if (unit === 'percent') {
      return this.formatter.percent(value / 100);
    }
    return estimated ? `≈ ${this.formatter.decimal(value)}` : this.formatter.number(value);
  }
}
