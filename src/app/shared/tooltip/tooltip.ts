import { DestroyRef, Directive, DOCUMENT, ElementRef, inject, input } from '@angular/core';

import { placeNear } from '../dropdown/placement';

const HOVER_DELAY_MS = 300;
let nextId = 0;

/** Text shown on hover and keyboard focus. Never the only place where an information lives. */
@Directive({
  selector: '[appTooltip]',
  host: {
    '(pointerenter)': 'onPointerEnter($event)',
    '(pointerleave)': 'hide()',
    '(focusin)': 'onFocus()',
    '(focusout)': 'hide()',
    '(click)': 'hide()',
    '(keydown.escape)': 'hide()',
  },
})
export class Tooltip {
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  private readonly document = inject(DOCUMENT);
  private bubble: HTMLElement | null = null;
  private timer: ReturnType<typeof setTimeout> | undefined;

  /** Nothing is shown when empty. */
  readonly text = input.required<string>({ alias: 'appTooltip' });
  readonly tooltipSide = input<'top' | 'bottom' | 'right'>('top');

  constructor() {
    inject(DestroyRef).onDestroy(() => {
      this.hide();
    });
  }

  protected onPointerEnter(event: PointerEvent): void {
    if (event.pointerType === 'mouse') {
      clearTimeout(this.timer);
      this.timer = setTimeout(() => {
        this.show();
      }, HOVER_DELAY_MS);
    }
  }

  protected onFocus(): void {
    if (this.host.matches(':focus-visible, :has(:focus-visible)')) {
      this.show();
    }
  }

  protected hide(): void {
    clearTimeout(this.timer);
    this.bubble?.remove();
    this.bubble = null;
    this.host.removeAttribute('aria-describedby');
  }

  private show(): void {
    const window = this.document.defaultView;
    if (!window || this.bubble || !this.text()) {
      return;
    }
    const bubble = this.document.createElement('div');
    bubble.id = `nsd-tooltip-${nextId++}`;
    bubble.className = 'nsd-tooltip';
    bubble.role = 'tooltip';
    bubble.popover = 'manual';
    bubble.textContent = this.text();
    this.document.body.append(bubble);
    bubble.showPopover();
    const { left, top } = placeNear(
      this.host.getBoundingClientRect(),
      bubble.getBoundingClientRect(),
      { width: window.innerWidth, height: window.innerHeight },
      { side: this.tooltipSide(), align: 'center', gap: 6 },
    );
    bubble.style.left = `${left}px`;
    bubble.style.top = `${top}px`;
    this.bubble = bubble;
    // An icon button is already named by its label: do not have it read twice.
    if (this.host.getAttribute('aria-label') !== this.text()) {
      this.host.setAttribute('aria-describedby', bubble.id);
    }
  }
}
