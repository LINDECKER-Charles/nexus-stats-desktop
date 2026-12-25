import { Component, input } from '@angular/core';

import { GainPipe } from '../../core/format/format.pipes';
import { UnknownValue } from '../unknown-value/unknown-value';

/** Signed change: green when positive, muted at zero, red when negative, a dash when unknown. */
@Component({
  selector: 'app-delta',
  imports: [GainPipe, UnknownValue],
  template: `
    @if (value() === null) {
      <app-unknown-value />
    } @else {
      {{ value() | gain }}
    }
  `,
  styles: `
    :host {
      color: var(--nsd-text-subdued);
      font-size: 12px;
      font-variant-numeric: tabular-nums;
      line-height: 16px;
      letter-spacing: 0.025em;
      white-space: nowrap;
    }

    :host(.is-positive) {
      color: var(--nsd-success-strong);
    }

    :host(.is-negative) {
      color: var(--nsd-danger-text);
    }
  `,
  host: {
    '[class.is-positive]': '(value() ?? 0) > 0',
    '[class.is-negative]': '(value() ?? 0) < 0',
  },
})
export class Delta {
  readonly value = input.required<number | null>();
}
