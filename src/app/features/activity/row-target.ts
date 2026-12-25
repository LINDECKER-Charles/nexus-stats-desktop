import { Directive, inject, input } from '@angular/core';
import { Router } from '@angular/router';

/**
 * Makes a whole row clickable for the mouse. The link it contains remains the way in for the
 * keyboard and for screen readers, so the row itself is not a control.
 */
@Directive({ selector: '[appRowTarget]', host: { '(click)': 'open($event)' } })
export class RowTarget {
  private readonly router = inject(Router);

  readonly commands = input.required<readonly string[]>({ alias: 'appRowTarget' });

  protected open(event: MouseEvent): void {
    const onControl = event.target instanceof Element && event.target.closest('a, button');
    if (!onControl) {
      void this.router.navigate([...this.commands()]);
    }
  }
}
