import { inject, Injectable } from '@angular/core';

import { LanguageService } from '../i18n/language.service';
import { Clock } from './clock';
import {
  formatLongDate,
  formatMonth,
  formatRelative,
  formatShortDate,
  formatTime,
} from './date-format';
import { formatCompact, formatGain, formatNumber } from './number-format';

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

  longDate(value: string): string {
    return formatLongDate(value, this.language.locale());
  }

  shortDate(value: string): string {
    return formatShortDate(value, this.language.locale());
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
