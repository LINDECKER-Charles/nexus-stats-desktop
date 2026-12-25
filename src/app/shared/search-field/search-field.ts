import { Component, ElementRef, input, model, viewChild } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiClose, mdiMagnify } from '@mdi/js';

import { Icon } from '../icon/icon';

@Component({
  selector: 'app-search-field',
  imports: [Icon, TranslocoPipe],
  template: `
    <app-icon class="search__icon" [path]="icons.search" [size]="20" />
    <input
      #field
      class="nsd-field"
      type="search"
      autocomplete="off"
      spellcheck="false"
      [attr.aria-label]="label()"
      [placeholder]="placeholder() || label()"
      [value]="value()"
      (input)="value.set(field.value)"
      (keydown.escape)="escape($event)"
    />
    @if (value()) {
      <button
        type="button"
        class="search__clear"
        [attr.aria-label]="'common.clear' | transloco"
        (click)="clear()"
      >
        <app-icon [path]="icons.clear" [size]="20" />
      </button>
    }
  `,
  styleUrl: './search-field.scss',
})
export class SearchField {
  protected readonly icons = { search: mdiMagnify, clear: mdiClose };
  private readonly field = viewChild.required<ElementRef<HTMLInputElement>>('field');

  readonly value = model('');
  readonly label = input.required<string>();
  readonly placeholder = input('');

  /** The first Escape empties the field; only the next one may close the dialog around. */
  protected escape(event: Event): void {
    if (this.value()) {
      event.stopPropagation();
      this.clear();
    }
  }

  protected clear(): void {
    this.value.set('');
    this.field().nativeElement.focus();
  }
}
