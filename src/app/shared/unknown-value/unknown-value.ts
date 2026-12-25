import { Component } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

/** A figure nobody observed: a dash on screen, words for screen readers. */
@Component({
  selector: 'app-unknown-value',
  imports: [TranslocoPipe],
  template: `
    <span aria-hidden="true">—</span>
    <span class="nsd-sr-only">{{ 'common.notObserved' | transloco }}</span>
  `,
})
export class UnknownValue {}
