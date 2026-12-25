import { DestroyRef, Directive, DOCUMENT, ElementRef, inject, input, signal } from '@angular/core';

import { watchAnchor } from './anchor-watch';
import { placeNear } from './placement';

/**
 * Floating panel in the browser's top layer, so no container clips it. Open it from a button
 * carrying `popovertarget`: the browser then handles Escape and clicks outside.
 */
@Directive({
  selector: '[appDropdown]',
  exportAs: 'appDropdown',
  host: {
    class: 'nsd-dropdown',
    popover: 'auto',
    '(beforetoggle)': 'onToggle($event)',
    '(click)': 'onClick($event)',
  },
})
export class Dropdown {
  private readonly panel = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  private readonly window = inject(DOCUMENT).defaultView;
  private readonly opened = signal(false);
  private stopWatching: (() => void) | undefined;

  readonly anchor = input.required<HTMLElement>({ alias: 'appDropdown' });
  readonly dropdownAlign = input<'start' | 'end'>('start');

  readonly isOpen = this.opened.asReadonly();

  constructor() {
    inject(DestroyRef).onDestroy(() => {
      this.stopWatching?.();
    });
  }

  close(): void {
    this.panel.hidePopover();
  }

  /** Choosing an entry closes the panel. */
  protected onClick(event: Event): void {
    if (event.target instanceof Element && event.target.closest('a, button')) {
      this.close();
    }
  }

  protected onToggle(event: ToggleEvent): void {
    const open = event.newState === 'open';
    this.opened.set(open);
    this.stopWatching?.();
    this.stopWatching = open ? this.placeAndWatch() : undefined;
  }

  /** Positions the panel, then closes it as soon as its anchor is no longer there. */
  private placeAndWatch(): (() => void) | undefined {
    const window = this.window;
    if (!window) {
      return undefined;
    }
    let stop: (() => void) | undefined;
    // The panel has no size before it is shown; this callback still runs before the first paint.
    const frame = window.requestAnimationFrame(() => {
      this.place(window);
      stop = watchAnchor(this.anchor(), window, () => {
        this.close();
      });
    });
    return () => {
      window.cancelAnimationFrame(frame);
      stop?.();
    };
  }

  private place(window: Window): void {
    const anchor = this.anchor().getBoundingClientRect();
    this.panel.style.minWidth = `${Math.max(anchor.width, 208)}px`;
    const { left, top } = placeNear(
      anchor,
      this.panel.getBoundingClientRect(),
      { width: window.innerWidth, height: window.innerHeight },
      { side: 'bottom', align: this.dropdownAlign(), gap: 4 },
    );
    this.panel.style.left = `${left}px`;
    this.panel.style.top = `${top}px`;
  }
}
