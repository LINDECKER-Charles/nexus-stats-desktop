import { Component, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

/** A figure that is not known: a dash on screen, words for screen readers and on hover. */
@Component({
  selector: 'app-unknown-value',
  imports: [TranslocoPipe],
  template: `
    <span aria-hidden="true" [title]="reason()">—</span>
    <span class="nsd-sr-only">{{ reason() || ('common.notObserved' | transloco) }}</span>
  `,
})
export class UnknownValue {
  /** Nobody looked, unless told otherwise. */
  readonly reason = input('');
}
