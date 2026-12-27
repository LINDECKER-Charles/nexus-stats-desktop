import { inject, Injectable } from '@angular/core';

import { LanguageService } from '../i18n/language.service';
import { Clock } from './clock';
import {
  formatHour,
  formatLongDate,
  formatMonth,
  formatNearDate,
  formatRelative,
  formatShortDate,
  formatTime,
  formatWeekday,
} from './date-format';
import {
  formatCompact,
  formatDecimal,
  formatGain,
  formatNumber,
  formatPercent,
} from './number-format';

/**
 * Formats in the active language. Every method reads signals, so calling it from a template or a
 * `computed` follows language changes and, for relative dates, time.
 */
@Injectable({ providedIn: 'root' })
export class Formatter {
  private readonly language = inject(LanguageService);
  private readonly clock = inject(Clock);

  number(value: number): string {
    return formatNumber(value, this.language.locale());
  }

  compact(value: number): string {
    return formatCompact(value, this.language.locale());
  }

  gain(value: number): string {
    return formatGain(value, this.language.locale());
  }

  decimal(value: number, signed = false): string {
    return formatDecimal(value, this.language.locale(), signed);
  }

  /** @param ratio 0.5 gives `50 %`. */
  percent(ratio: number, signed = false): string {
    return formatPercent(ratio, this.language.locale(), signed);
  }

  /** @param index From 0 for Monday. */
  weekday(index: number, style: 'short' | 'long'): string {
    return formatWeekday(index, style, this.language.locale());
  }

  hour(hour: number): string {
    return formatHour(hour, this.language.locale());
  }

  longDate(value: string): string {
    return formatLongDate(value, this.language.locale());
  }

  shortDate(value: string): string {
    return formatShortDate(value, this.language.locale());
  }

  /** Short, with the year when it is not the current one. */
  nearDate(value: string): string {
    return formatNearDate(value, this.clock.now(), this.language.locale());
  }

  month(year: number, month: number): string {
    return formatMonth(year, month, this.language.locale());
  }

  time(value: string): string {
    return formatTime(value, this.language.locale());
  }

  relative(value: string): string {
    return formatRelative(value, this.clock.now(), this.language.locale());
  }
}
