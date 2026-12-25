import { Component, input } from '@angular/core';

import { FullNumberPipe } from '../../core/format/format.pipes';
import { Delta } from '../delta/delta';
import { Icon } from '../icon/icon';
import { UnknownValue } from '../unknown-value/unknown-value';

/** Labelled total with the change of the day. What is projected goes below. */
@Component({
  selector: 'app-stat-tile',
  imports: [Delta, FullNumberPipe, Icon, UnknownValue],
  template: `
    <p class="tile__label">{{ label() }}</p>
    <p class="tile__line">
      <app-icon [path]="icon()" />
      <span class="tile__value">
        @if (value() === null) {
          <app-unknown-value [reason]="unknown()" />
        } @else {
          {{ text() || (value() | fullNumber) }}
        }
      </span>
      @if (delta() !== undefined) {
        <span class="tile__delta">
          <app-delta [value]="delta() ?? null" />
          @if (deltaLabel()) {
            <span class="tile__period">{{ deltaLabel() }}</span>
          }
        </span>
      }
    </p>
    <ng-content />
  `,
  styleUrl: './stat-tile.scss',
  host: { '[class.is-headline]': "size() === 'lg'" },
})
export class StatTile {
  readonly label = input.required<string>();
  readonly icon = input.required<string>();
  /** `null` when unknown, which is not zero. */
  readonly value = input.required<number | null>();
  /** Why the value is unknown, when it is not that nobody looked. */
  readonly unknown = input('');
  /** Written instead of the number, for a rate or an average. */
  readonly text = input('');
  /** Omit it to hide the change; `null` shows it as unknown. */
  readonly delta = input<number | null | undefined>(undefined);
  /** Period of the change, such as "today". */
  readonly deltaLabel = input('');
  readonly size = input<'md' | 'lg'>('md');
}
