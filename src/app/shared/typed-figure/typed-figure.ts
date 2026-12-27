import { Component, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { FullNumberPipe, LongDatePipe, NearDatePipe } from '../../core/format/format.pipes';
import type { TypedCounter } from '../../core/ipc/bindings/TypedCounter';
import { Delta } from '../delta/delta';
import { UnknownValue } from '../unknown-value/unknown-value';

/** Latest number typed for a counter, with what it gained and since when. */
@Component({
  selector: 'app-typed-figure',
  imports: [Delta, FullNumberPipe, LongDatePipe, NearDatePipe, TranslocoPipe, UnknownValue],
  template: `
    <p class="label">{{ label() }}</p>
    @if (counter(); as typed) {
      <p class="value" [title]="'typed.on' | transloco: { date: typed.day | longDate }">
        {{ typed.value | fullNumber }}
      </p>
      @if (typed.gain; as gain) {
        <p class="gain">
          <app-delta [value]="gain.amount" />
          <span>
            {{ 'typed.since' | transloco: { date: gain.since | nearDate } }}
          </span>
        </p>
      }
    } @else {
      <p class="value"><app-unknown-value [reason]="'typed.never' | transloco" /></p>
    }
  `,
  styles: `
    @use '../../../theme/mixins' as *;

    :host {
      display: block;
      min-width: 0;
      font-variant-numeric: tabular-nums;
    }

    .label,
    .gain {
      color: var(--nsd-text-subdued);
      @include body-sm;
    }

    // Breaks before the day rather than inside it.
    .gain {
      display: flex;
      flex-wrap: wrap;
      gap: 0 4px;
    }

    .value {
      color: var(--nsd-text-strong);
      font-weight: 600;
    }
  `,
})
export class TypedFigure {
  readonly label = input.required<string>();
  readonly counter = input.required<TypedCounter | null>();
}
