import { booleanAttribute, Component, input, output } from '@angular/core';

/**
 * Neutral switch. Controlled: it shows `checked` and only asks for a change, so that a rejected
 * save leaves it on what is really stored.
 */
@Component({
  selector: 'app-switch',
  template: `
    <button
      type="button"
      role="switch"
      class="switch"
      [disabled]="disabled()"
      [attr.aria-checked]="checked()"
      [attr.aria-label]="label()"
      (click)="toggled.emit(!checked())"
    >
      <span class="switch__thumb"></span>
    </button>
  `,
  styleUrl: './switch.scss',
})
export class Switch {
  readonly checked = input.required<boolean>();
  readonly label = input.required<string>();
  readonly disabled = input(false, { transform: booleanAttribute });
  readonly toggled = output<boolean>();
}
