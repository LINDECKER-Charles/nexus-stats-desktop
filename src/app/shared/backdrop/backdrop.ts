import { Component, input } from '@angular/core';

/** Blurred picture fading into the page, behind its header. The page scrolls it away. */
@Component({
  selector: 'app-backdrop',
  template: `
    @if (image(); as url) {
      <img class="picture" alt="" [src]="url" />
    }
  `,
  styles: `
    :host {
      position: absolute;
      inset: 0 0 auto;
      z-index: -1;
      height: 280px;
      overflow: hidden;
      pointer-events: none;

      &::after {
        content: '';
        position: absolute;
        inset: 0;
        background: linear-gradient(
          color-mix(in srgb, var(--nsd-surface-base) 50%, transparent),
          var(--nsd-surface-base)
        );
      }
    }

    .picture {
      width: 100%;
      height: 100%;
      object-fit: cover;
      scale: 1.3;
      filter: blur(64px) saturate(2) brightness(0.75);
    }
  `,
  host: { 'aria-hidden': 'true' },
})
export class Backdrop {
  readonly image = input.required<string | null>();
}
