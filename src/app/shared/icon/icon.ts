import { Component, input } from '@angular/core';

/** Decorative glyph from `@mdi/js`: the accessible name belongs to what surrounds it. */
@Component({
  selector: 'app-icon',
  template: `
    <svg viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path [attr.d]="path()" /></svg>
  `,
  styles: `
    :host {
      display: inline-flex;
      flex: none;
      width: var(--nsd-icon-size, 16px);
      height: var(--nsd-icon-size, 16px);
    }

    svg {
      width: 100%;
      height: 100%;
      fill: currentcolor;
    }
  `,
  host: { '[style.--nsd-icon-size]': "size() === null ? null : size() + 'px'" },
})
export class Icon {
  readonly path = input.required<string>();
  /** Pixels; inherited from the control holding the icon when omitted, 16 by default. */
  readonly size = input<number | null>(null);
}
