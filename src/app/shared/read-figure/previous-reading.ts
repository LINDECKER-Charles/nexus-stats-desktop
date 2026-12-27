import { Component, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { FullNumberPipe, NearDatePipe } from '../../core/format/format.pipes';
import type { CounterReading } from '../../core/ipc/bindings/CounterReading';

/** Last value of an earlier day, as it is: YouTube forbids figures computed from its own. */
@Component({
  selector: 'app-previous-reading',
  imports: [FullNumberPipe, NearDatePipe, TranslocoPipe],
  template: `
    @if (reading()?.previous; as previous) {
      {{
        'videos.previous'
          | transloco
            : { value: previous.value | fullNumber, date: onOneLine(previous.day | nearDate) }
      }}
    }
  `,
  styles: `
    @use '../../../theme/mixins' as *;

    :host {
      display: block;
      color: var(--nsd-text-subdued);
      @include body-sm;
    }

    :host(:empty) {
      display: none;
    }
  `,
})
export class PreviousReading {
  readonly reading = input.required<CounterReading | null>();

  protected onOneLine(date: string): string {
    return date.replaceAll(' ', '\u00a0');
  }
}
