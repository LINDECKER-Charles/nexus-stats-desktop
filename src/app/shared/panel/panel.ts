import { Component, type ElementRef, input, viewChild } from '@angular/core';

/** Titled surface. Project controls in the header with `panelActions`. */
@Component({
  selector: 'app-panel',
  template: `
    @if (heading()) {
      <div class="panel__header">
        <h2
          #title
          tabindex="-1"
          class="panel__title"
          [class]="size() === 'sm' ? 'nsd-heading-sm' : 'nsd-heading-xs'"
        >
          {{ heading() }}
        </h2>
        <ng-content select="[panelActions]" />
      </div>
    }
    <ng-content />
  `,
  styleUrl: './panel.scss',
})
export class Panel {
  private readonly title = viewChild<ElementRef<HTMLElement>>('title');

  readonly heading = input<string>('');
  /** `sm` is 24/32, for the main blocks of a page; `xs` is 18/28. */
  readonly size = input<'sm' | 'xs'>('xs');

  /** For a control that disappears once used: the focus must land somewhere. */
  focusHeading(): void {
    this.title()?.nativeElement.focus({ preventScroll: true });
  }
}
