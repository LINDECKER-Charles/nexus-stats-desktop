import { Component, input, model } from '@angular/core';

export interface RadioOption<T> {
  readonly value: T;
  readonly label: string;
  readonly hint?: string;
}

let nextId = 0;

/** Question with a few answers, all visible. Native radios: arrows move, Tab leaves the group. */
@Component({
  selector: 'app-radio-group',
  template: `
    <fieldset class="group">
      <legend class="nsd-label">{{ legend() }}</legend>
      <div class="options">
        @for (option of options(); track option.value) {
          <label class="option">
            <input
              class="radio"
              type="radio"
              [name]="name"
              [checked]="option.value === value()"
              (change)="value.set(option.value)"
            />
            <span class="option__text">
              <span class="option__label">{{ option.label }}</span>
              @if (option.hint) {
                <span class="option__hint">{{ option.hint }}</span>
              }
            </span>
          </label>
        }
      </div>
    </fieldset>
  `,
  styleUrl: './radio-group.scss',
})
export class RadioGroup<T> {
  protected readonly name = `nsd-radio-${nextId++}`;

  readonly legend = input.required<string>();
  readonly options = input.required<readonly RadioOption<T>[]>();
  readonly value = model.required<T>();
}
