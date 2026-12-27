import {
  booleanAttribute,
  Component,
  computed,
  ElementRef,
  input,
  model,
  signal,
  viewChild,
} from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { FullNumberPipe, NearDatePipe } from '../../core/format/format.pipes';
import type { TypedCounter } from '../../core/ipc/bindings/TypedCounter';
import { readCount } from './read-count';

let nextId = 0;

/** Field for a counter, empty until the user types it: the last number is only recalled below. */
@Component({
  selector: 'app-count-field',
  imports: [FullNumberPipe, NearDatePipe, TranslocoPipe],
  template: `
    <label class="nsd-label" [attr.for]="id">
      {{ label() }}
      @if (about()) {
        <span class="nsd-sr-only">, {{ about() }}</span>
      }
    </label>
    <input
      #field
      class="nsd-field"
      type="text"
      inputmode="numeric"
      autocomplete="off"
      maxlength="30"
      [id]="id"
      [value]="text()"
      [readOnly]="locked()"
      [attr.aria-invalid]="wrong() || null"
      [attr.aria-describedby]="describedBy()"
      (input)="text.set(field.value)"
      (blur)="left.set(true)"
    />
    @if (wrong()) {
      <p class="nsd-field-error" role="alert" [id]="id + '-error'">
        {{ 'typed.invalid' | transloco }}
      </p>
    }
    @if (last(); as typed) {
      <p class="nsd-hint" [id]="id + '-last'">
        {{
          'typed.last' | transloco: { value: typed.value | fullNumber, date: typed.day | nearDate }
        }}
      </p>
    } @else if (last() === null) {
      <p class="nsd-hint" [id]="id + '-last'">{{ 'typed.never' | transloco }}</p>
    }
  `,
  styles: `
    :host {
      display: block;
      min-width: 0;
    }
  `,
})
export class CountField {
  private readonly field = viewChild.required<ElementRef<HTMLInputElement>>('field');
  protected readonly id = `nsd-count-${nextId++}`;
  protected readonly left = signal(false);

  /** As typed. */
  readonly text = model.required<string>();
  readonly label = input.required<string>();
  /** Tells the fields of a list apart. */
  readonly name = input('');
  /** What the counter belongs to, for screen readers, when several fields have the same label. */
  readonly about = input('');
  /** Omit it where there cannot be any. */
  readonly last = input<TypedCounter | null | undefined>(undefined);
  /** Shows a mistake even before the field is left. */
  readonly checked = input(false, { transform: booleanAttribute });
  readonly locked = input(false, { transform: booleanAttribute });

  readonly invalid = computed(() => readCount(this.text()) === 'invalid');
  protected readonly wrong = computed(() => this.invalid() && (this.left() || this.checked()));
  protected readonly describedBy = computed(() => {
    const ids = [
      ...(this.wrong() ? [`${this.id}-error`] : []),
      ...(this.last() === undefined ? [] : [`${this.id}-last`]),
    ];
    return ids.join(' ') || null;
  });

  focus(): void {
    this.field().nativeElement.focus();
  }
}
