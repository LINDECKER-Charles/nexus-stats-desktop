import { Component, input, model } from '@angular/core';

import { CountBadge } from '../count-badge/count-badge';

export interface TabOption<T> {
  readonly value: T;
  readonly label: string;
  readonly count?: number;
}

/** Choice between a few views. `underline` splits a page, `segmented` switches inside a panel. */
@Component({
  selector: 'app-tabs',
  imports: [CountBadge],
  template: `
    @for (option of options(); track option.value) {
      <button
        type="button"
        class="tab"
        [attr.aria-pressed]="option.value === value()"
        (click)="value.set(option.value)"
      >
        {{ option.label }}
        @if (option.count !== undefined) {
          <app-count-badge class="tab__count" [value]="option.count" />
        }
      </button>
    }
  `,
  styleUrl: './tabs.scss',
  host: {
    role: 'group',
    '[attr.aria-label]': 'label()',
    '[class.is-segmented]': "appearance() === 'segmented'",
  },
})
export class Tabs<T> {
  readonly options = input.required<readonly TabOption<T>[]>();
  readonly value = model.required<T>();
  readonly label = input.required<string>();
  readonly appearance = input<'underline' | 'segmented'>('underline');
}
