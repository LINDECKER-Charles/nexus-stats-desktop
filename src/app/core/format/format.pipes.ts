import { inject, Pipe, type PipeTransform } from '@angular/core';

import { Formatter } from './formatter';

// Impure so that a language change or a clock tick is picked up with unchanged inputs.

type Maybe<T> = T | null | undefined;

const MISSING = '—';

abstract class FormatPipe<T> implements PipeTransform {
  protected readonly formatter = inject(Formatter);

  transform(value: Maybe<T>): string {
    return value === null || value === undefined ? MISSING : this.format(value);
  }

  protected abstract format(value: T): string;
}

@Pipe({ name: 'fullNumber', pure: false })
export class FullNumberPipe extends FormatPipe<number> implements PipeTransform {
  protected format(value: number): string {
    return this.formatter.number(value);
  }
}

@Pipe({ name: 'compactNumber', pure: false })
export class CompactNumberPipe extends FormatPipe<number> implements PipeTransform {
  protected format(value: number): string {
    return this.formatter.compact(value);
  }
}

@Pipe({ name: 'gain', pure: false })
export class GainPipe extends FormatPipe<number> implements PipeTransform {
  protected format(value: number): string {
    return this.formatter.gain(value);
  }
}

@Pipe({ name: 'decimal', pure: false })
export class DecimalPipe extends FormatPipe<number> implements PipeTransform {
  protected format(value: number): string {
    return this.formatter.decimal(value);
  }
}

@Pipe({ name: 'percent', pure: false })
export class PercentPipe extends FormatPipe<number> implements PipeTransform {
  protected format(ratio: number): string {
    return this.formatter.percent(ratio);
  }
}

@Pipe({ name: 'longDate', pure: false })
export class LongDatePipe extends FormatPipe<string> implements PipeTransform {
  protected format(value: string): string {
    return this.formatter.longDate(value);
  }
}

@Pipe({ name: 'shortDate', pure: false })
export class ShortDatePipe extends FormatPipe<string> implements PipeTransform {
  protected format(value: string): string {
    return this.formatter.shortDate(value);
  }
}

@Pipe({ name: 'nearDate', pure: false })
export class NearDatePipe extends FormatPipe<string> implements PipeTransform {
  protected format(value: string): string {
    return this.formatter.nearDate(value);
  }
}

@Pipe({ name: 'clockTime', pure: false })
export class ClockTimePipe extends FormatPipe<string> implements PipeTransform {
  protected format(value: string): string {
    return this.formatter.time(value);
  }
}

@Pipe({ name: 'relativeTime', pure: false })
export class RelativeTimePipe extends FormatPipe<string> implements PipeTransform {
  protected format(value: string): string {
    return this.formatter.relative(value);
  }
}
