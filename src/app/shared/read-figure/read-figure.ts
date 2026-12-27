import { Component, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { FullNumberPipe } from '../../core/format/format.pipes';
import type { CounterReading } from '../../core/ipc/bindings/CounterReading';
import { PreviousReading } from './previous-reading';

/** Counter of a platform: its label, its latest value and the previous one. */
@Component({
  selector: 'app-read-figure',
  imports: [FullNumberPipe, PreviousReading, TranslocoPipe],
  template: `
    <p class="label">{{ label() }}</p>
    @if (reading(); as latest) {
      <p class="value">{{ latest.value | fullNumber }}</p>
      <app-previous-reading [reading]="latest" />
    } @else {
      <p class="unknown" [title]="'videos.unknownWhy' | transloco">
        {{ 'videos.unknown' | transloco }}
      </p>
    }
  `,
  styles: `
    @use '../../../theme/mixins' as *;

    :host {
      display: block;
      min-width: 0;
    }

    .label,
    .unknown {
      color: var(--nsd-text-subdued);
    }

    .label {
      @include body-sm;
    }

    .value {
      color: var(--nsd-text-strong);
      font-weight: 600;
      font-variant-numeric: tabular-nums;
    }
  `,
})
export class ReadFigure {
  readonly label = input.required<string>();
  /** `null` when the platform does not give it, which is not zero. */
  readonly reading = input.required<CounterReading | null>();
}
