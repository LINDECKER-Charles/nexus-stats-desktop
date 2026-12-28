import { Component, computed, inject, input, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiChartBar } from '@mdi/js';

import { Formatter } from '../../../core/format/formatter';
import { Translator } from '../../../core/i18n/translator';
import type { VideoCounter } from '../../../core/ipc/bindings/VideoCounter';
import type { VideoDay } from '../../../core/ipc/bindings/VideoDay';
import { ChartView } from '../../../shared/chart-view/chart-view';
import { ChartViewToggle } from '../../../shared/chart-view/chart-view-toggle';
import { EmptyState } from '../../../shared/empty-state/empty-state';
import { Panel } from '../../../shared/panel/panel';
import { videoSeries } from './video-series';

const COLORS: Readonly<Record<VideoCounter, string>> = {
  views: 'var(--nsd-chart-views)',
  likes: 'var(--nsd-chart-endorsements)',
  comments: 'var(--nsd-chart-downloads)',
};

/** One counter of a video, day after day. Without any total of the period: nothing is computed. */
@Component({
  selector: 'app-video-chart',
  imports: [ChartView, ChartViewToggle, EmptyState, Panel, TranslocoPipe],
  template: `
    <app-panel [heading]="heading()">
      @if (series().points.length > 0) {
        <app-chart-view-toggle panelActions [(asTable)]="asTable" />
      }
      @if (series().points.length > 0) {
        @if (series().kind === 'gained') {
          <p class="late nsd-body-sm nsd-subdued">{{ 'videos.chart.late' | transloco }}</p>
        } @else if (late()) {
          <p class="late nsd-body-sm nsd-subdued">{{ 'videos.chart.coming' | transloco }}</p>
        }
        <app-chart-view
          newestFirst
          [points]="series().points"
          [asTable]="asTable()"
          [color]="color()"
          [label]="heading()"
          [rowHeading]="'chart.day' | transloco"
          [valueHeading]="'counters.' + counter() | transloco"
        />
      } @else {
        <app-empty-state
          compact
          [icon]="icon"
          [heading]="'videos.chart.nothing' | transloco"
          [message]="'videos.chart.nothingWhy' | transloco"
        />
      }
    </app-panel>
  `,
  styles: `
    :host {
      display: block;
      min-width: 0;
    }

    .late {
      margin-bottom: 12px;
    }
  `,
})
export class VideoChart {
  private readonly formatter = inject(Formatter);
  private readonly translator = inject(Translator);
  protected readonly icon = mdiChartBar;
  protected readonly asTable = signal(false);

  readonly counter = input.required<VideoCounter>();
  readonly days = input.required<readonly VideoDay[]>();
  /** The platform gives the gains of each day, later: until then the curve is made of totals. */
  readonly late = input(false);

  protected readonly series = computed(() =>
    videoSeries(this.days(), this.counter(), {
      shortDay: (day) => this.formatter.shortDate(day),
      longDay: (day) => this.formatter.longDate(day),
      unknown: (kind) =>
        this.translator.translate(
          kind === 'gained' ? 'videos.chart.notGiven' : 'common.notObserved',
        ),
    }),
  );
  protected readonly color = computed(() => COLORS[this.counter()]);
  protected readonly heading = computed(() =>
    this.translator.translate(`videos.chart.${this.series().kind}.${this.counter()}`),
  );
}
