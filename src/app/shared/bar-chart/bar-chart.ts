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

import { Formatter } from '../../core/format/formatter';
import { Translator } from '../../core/i18n/translator';
import { type BarBox, barBox, barScale, labelledBars, levelOf } from './bar-scale';
import type { ChartPoint, ChartUnit } from './chart-point';
import { ChartValuePipe } from './chart-value.pipe';

const LABEL_WIDTH = 64;
const MARKERS = ['release', 'update'] as const;

/**
 * Single series of counts over time. A count corrected downwards draws a bar below zero. Bars are
 * reachable with the arrow keys; `ChartView` pairs the chart with a table.
 */
@Component({
  selector: 'app-bar-chart',
  imports: [ChartValuePipe, TranslocoPipe],
  templateUrl: './bar-chart.html',
  styleUrl: './bar-chart.scss',
  host: { '[style.--bar-color]': 'color()' },
})
export class BarChart {
  readonly points = input.required<readonly ChartPoint[]>();
  /** Names the chart for screen readers. */
  readonly label = input.required<string>();
  readonly color = input('var(--nsd-chart-downloads)');
  readonly unit = input<ChartUnit>('count');

  private readonly formatter = inject(Formatter);
  private readonly translator = inject(Translator);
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
  /** Why values are missing, each reason once. */
  protected readonly gaps = computed(() => {
    const missing = this.points().filter((point) => point.value === null);
    const unseen = this.translator.translate('common.notObserved');
    return [...new Set(missing.map((point) => point.unknown ?? unseen))].join(' · ');
  });
  protected readonly hasEstimates = computed(() =>
    this.points().some((point) => point.estimated === true),
  );
  protected readonly markers = computed(() =>
    MARKERS.filter((marker) => this.points().some((point) => point.marker === marker)),
  );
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
  private readonly lastFocused = signal(Infinity);
  /** Only one bar takes part in the tab order: the last one used, the most recent at first. */
  protected readonly tabStop = computed(() =>
    // The next points may be fewer.
    Math.min(this.lastFocused(), this.points().length - 1),
  );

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

  protected tickLabel(value: number): string {
    return this.unit() === 'percent'
      ? this.formatter.percent(value / 100)
      : this.formatter.compact(value);
  }

  protected level(value: number): number {
    return levelOf(value, this.scale());
  }

  protected onFocus(index: number): void {
    this.lastFocused.set(index);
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
