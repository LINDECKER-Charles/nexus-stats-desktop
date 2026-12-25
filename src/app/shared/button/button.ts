import { booleanAttribute, computed, Directive, input } from '@angular/core';

export type ButtonVariant = 'primary' | 'secondary' | 'tertiary' | 'danger';
export type ButtonSize = 'sm' | 'md';
export type ButtonShape = 'default' | 'icon' | 'round';

/** Styles native buttons and links, which keep their semantics and keyboard behaviour. */
@Directive({
  selector: 'button[appButton], a[appButton]',
  host: {
    '[class]': 'classes()',
    '[attr.aria-busy]': 'busy() || null',
    '[attr.aria-disabled]': 'busy() || blocked() || null',
    '(click)': 'onClick($event)',
  },
})
export class Button {
  readonly variant = input<ButtonVariant | ''>('secondary', { alias: 'appButton' });
  readonly size = input<ButtonSize>('md');
  /** `icon` is a square, `round` the 40 px header button: both need an `aria-label`. */
  readonly shape = input<ButtonShape>('default');
  /** Replaces the icon with a spinner and ignores clicks, without losing focus. */
  readonly busy = input(false, { transform: booleanAttribute });

  /** Like `disabled`, but keeps the focus when a click is what made the button useless. */
  readonly blocked = input(false, { transform: booleanAttribute });

  protected readonly classes = computed(() => {
    const classes = ['nsd-button', `nsd-button--${this.variant() || 'secondary'}`];
    if (this.size() === 'sm') {
      classes.push('nsd-button--sm');
    }
    if (this.shape() !== 'default') {
      classes.push(`nsd-button--${this.shape()}`);
    }
    if (this.busy()) {
      classes.push('nsd-button--busy');
    }
    return classes.join(' ');
  });

  protected onClick(event: Event): void {
    if (this.busy() || this.blocked()) {
      event.preventDefault();
      event.stopImmediatePropagation();
    }
  }
}
