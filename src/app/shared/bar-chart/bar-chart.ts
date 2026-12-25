import {
  afterNextRender,
  Component,
  computed,
  DestroyRef,
  ElementRef,
  inject,
  input,
  signal,
  viewChild,
} from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { CompactNumberPipe, FullNumberPipe } from '../../core/format/format.pipes';
import { type BarBox, barBox, barScale, labelledBars, levelOf } from './bar-scale';

export interface ChartPoint {
  /** Under the axis. */
  readonly label: string;
  /** In the tooltip and for screen readers. */
  readonly title: string;
  /** `null` when not observed, which is drawn differently from zero. */
  readonly value: number | null;
}

const LABEL_WIDTH = 64;

/**
 * Single series of counts over time. A count corrected downwards draws a bar below zero. Bars are reachable with the arrow keys; pair the chart with
 * a table for the rest, as `HistoryChart` does.
 */
@Component({
  selector: 'app-bar-chart',
  imports: [CompactNumberPipe, FullNumberPipe, TranslocoPipe],
  templateUrl: './bar-chart.html',
  styleUrl: './bar-chart.scss',
  host: { '[style.--bar-color]': 'color()' },
})
export class BarChart {
  readonly points = input.required<readonly ChartPoint[]>();
  /** Names the chart for screen readers. */
  readonly label = input.required<string>();
  readonly color = input('var(--nsd-chart-downloads)');

  private readonly plot = viewChild.required<ElementRef<HTMLElement>>('plot');
  private readonly width = signal(0);
  protected readonly active = signal<number | null>(null);

  protected readonly scale = computed(() => {
    const values = this.points().map((point) => point.value ?? 0);
    return barScale(Math.min(0, ...values), Math.max(0, ...values));
  });
  protected readonly boxes = computed<BarBox[]>(() =>
    this.points().map((point) => barBox(point.value, this.scale())),
  );
  protected readonly labelled = computed(() =>
    labelledBars(this.points().length, this.width(), LABEL_WIDTH),
  );
  protected readonly hasGaps = computed(() => this.points().some((point) => point.value === null));
  protected readonly activePoint = computed(() => {
    const index = this.active();
    return index === null ? null : (this.points()[index] ?? null);
  });
  /** Above the bar, or above the zero line for a bar going down. */
  protected readonly tooltipBottom = computed(() => {
    const box = this.boxes()[this.active() ?? 0];
    return box ? box.bottom + box.height : 0;
  });
  protected readonly tooltipLeft = computed(
    () => (((this.active() ?? 0) + 0.5) / this.points().length) * 100,
  );
  /** Only one bar takes part in the tab order: the last one used, the most recent at first. */
  protected readonly tabStop = signal<number | null>(null);

  constructor() {
    const destroyRef = inject(DestroyRef);
    afterNextRender(() => {
      const observer = new ResizeObserver(([entry]) => {
        this.width.set(entry?.contentRect.width ?? 0);
      });
      observer.observe(this.plot().nativeElement);
      destroyRef.onDestroy(() => {
        observer.disconnect();
      });
    });
  }

  protected level(value: number): number {
    return levelOf(value, this.scale());
  }

  protected isTabStop(index: number): boolean {
    return index === (this.tabStop() ?? this.points().length - 1);
  }

  protected onFocus(index: number): void {
    this.tabStop.set(index);
    this.active.set(index);
  }

  protected onKeydown(event: KeyboardEvent, index: number): void {
    const last = this.points().length - 1;
    const targets: Partial<Record<string, number>> = {
      ArrowLeft: Math.max(index - 1, 0),
      ArrowRight: Math.min(index + 1, last),
      Home: 0,
      End: last,
    };
    const target = targets[event.key];
    if (target === undefined) {
      return;
    }
    event.preventDefault();
    const bar = this.plot().nativeElement.querySelectorAll<HTMLElement>('.bar')[target];
    bar?.focus();
  }
}
