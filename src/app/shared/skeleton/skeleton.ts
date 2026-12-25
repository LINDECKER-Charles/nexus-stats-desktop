import { booleanAttribute, Component, input } from '@angular/core';

/** Pulsing block standing in for content of the same size. */
@Component({
  selector: 'app-skeleton',
  template: '',
  styles: `
    :host {
      display: block;
      max-width: 100%;
      border-radius: var(--nsd-radius-sm);
      background: var(--nsd-surface-translucent-mid);
      animation: nsd-pulse 2s cubic-bezier(0.4, 0, 0.6, 1) infinite;
    }

    :host(.is-round) {
      border-radius: var(--nsd-radius-full);
    }
  `,
  host: {
    'aria-hidden': 'true',
    '[class.is-round]': 'round()',
    '[style.width]': 'width()',
    '[style.height]': 'height()',
  },
})
export class Skeleton {
  readonly width = input('100%');
  readonly height = input('16px');
  readonly round = input(false, { transform: booleanAttribute });
}
