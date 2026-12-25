import {
  DestroyRef,
  Directive,
  DOCUMENT,
  effect,
  ElementRef,
  inject,
  input,
  output,
} from '@angular/core';

/** Reports that its element scrolled into view, to fetch what comes next. */
@Directive({ selector: '[appNearEnd]' })
export class NearEnd {
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  private readonly window = inject(DOCUMENT).defaultView;
  private observer: IntersectionObserver | null = null;

  /**
   * Whether to watch. Turning it off then on asks the browser again, which is what makes a list
   * shorter than the window fetch its next page.
   */
  readonly watching = input.required<boolean>({ alias: 'appNearEnd' });
  readonly reached = output();

  constructor() {
    effect(() => {
      this.disconnect();
      if (this.watching()) {
        this.connect();
      }
    });
    inject(DestroyRef).onDestroy(() => {
      this.disconnect();
    });
  }

  private connect(): void {
    if (!this.window || !('IntersectionObserver' in this.window)) {
      return;
    }
    this.observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting)) {
        this.reached.emit();
      }
    });
    this.observer.observe(this.element);
  }

  private disconnect(): void {
    this.observer?.disconnect();
    this.observer = null;
  }
}
