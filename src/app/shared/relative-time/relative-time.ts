import { Component, computed, inject, input } from '@angular/core';

import { Formatter } from '../../core/format/formatter';
import { Tooltip } from '../tooltip/tooltip';

/** `3 hr. ago`, with the exact timestamp in a tooltip. */
@Component({
  selector: 'app-relative-time',
  imports: [Tooltip],
  template: `<time [attr.datetime]="value()" [appTooltip]="exact()">{{ text() }}</time>`,
  styles: `
    :host {
      white-space: nowrap;
    }
  `,
})
export class RelativeTime {
  private readonly formatter = inject(Formatter);

  /** ISO instant. */
  readonly value = input.required<string>();

  protected readonly text = computed(() => this.formatter.relative(this.value()));
  protected readonly exact = computed(
    () => `${this.formatter.longDate(this.value())}, ${this.formatter.time(this.value())}`,
  );
}
