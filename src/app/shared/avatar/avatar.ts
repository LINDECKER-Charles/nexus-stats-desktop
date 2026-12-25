import { Component, input, linkedSignal } from '@angular/core';
import { mdiAccount } from '@mdi/js';

import { Icon } from '../icon/icon';

/** Round member picture. Decorative: the member name is always written beside it. */
@Component({
  selector: 'app-avatar',
  imports: [Icon],
  template: `
    @if (src(); as url) {
      @if (!failed()) {
        <img [src]="url" alt="" loading="lazy" decoding="async" (error)="failed.set(true)" />
      } @else {
        <app-icon [path]="fallback" [size]="size() * 0.6" />
      }
    } @else {
      <app-icon [path]="fallback" [size]="size() * 0.6" />
    }
  `,
  styles: `
    :host {
      display: inline-flex;
      flex: none;
      align-items: center;
      justify-content: center;
      overflow: hidden;
      border-radius: var(--nsd-radius-full);
      background: var(--nsd-surface-translucent-mid);
      color: var(--nsd-text-subdued);
    }

    img {
      width: 100%;
      height: 100%;
      object-fit: cover;
    }
  `,
  host: { '[style.width.px]': 'size()', '[style.height.px]': 'size()' },
})
export class Avatar {
  readonly src = input.required<string | null>();
  readonly size = input(32);

  protected readonly fallback = mdiAccount;
  protected readonly failed = linkedSignal({ source: this.src, computation: () => false });
}
