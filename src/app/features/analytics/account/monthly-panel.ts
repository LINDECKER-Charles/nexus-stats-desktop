import { Component, computed, inject, input, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiChartBar } from '@mdi/js';

import { Formatter } from '../../../core/format/formatter';
import { Translator } from '../../../core/i18n/translator';
import type { AnalyticsMonth } from '../../../core/ipc/bindings/AnalyticsMonth';
import type { ChartPoint } from '../../../shared/bar-chart/chart-point';
import { ChartView } from '../../../shared/chart-view/chart-view';
import { ChartViewToggle } from '../../../shared/chart-view/chart-view-toggle';
import { EmptyState } from '../../../shared/empty-state/empty-state';
import { Panel } from '../../../shared/panel/panel';
import { type TabOption, Tabs } from '../../../shared/tabs/tabs';
import { gapKey } from '../unknown-reason';

const METRICS = ['downloads', 'uniqueDownloads', 'uniqueShare'] as const;

type MonthlyMetric = (typeof METRICS)[number];

/** Every month since the first download, whatever the period chosen. */
@Component({
  selector: 'app-monthly-panel',
  imports: [ChartView, ChartViewToggle, EmptyState, Panel, Tabs, TranslocoPipe],
  template: `
    <app-panel [heading]="'analytics.monthly.title' | transloco">
      <app-chart-view-toggle panelActions [(asTable)]="asTable" />
      @if (points().length === 0) {
        <app-empty-state
          compact
          [icon]="icon"
          [heading]="
            (loading() ? 'analytics.monthly.noneYet' : 'analytics.monthly.none') | transloco
          "
        />
      } @else {
        <app-tabs [label]="'chart.metric' | transloco" [options]="metrics()" [(value)]="metric" />
        @if (loading()) {
          <p class="note nsd-body-sm nsd-subdued">{{ 'analytics.monthly.loading' | transloco }}</p>
        }
        <app-chart-view
          newestFirst
          class="chart"
          [points]="points()"
          [asTable]="asTable()"
          [unit]="metric() === 'uniqueShare' ? 'percent' : 'count'"
          [label]="('analytics.monthly.title' | transloco) + ', ' + metricLabel()"
          [rowHeading]="'chart.month' | transloco"
          [valueHeading]="metricLabel()"
        />
      }
    </app-panel>
  `,
  styles: `
    :host {
      display: block;
      min-width: 0;
    }

    .note {
      margin-top: 12px;
    }

    .chart {
      margin-top: 16px;
    }
  `,
})
export class MonthlyPanel {
  private readonly formatter = inject(Formatter);
  private readonly translator = inject(Translator);
  protected readonly icon = mdiChartBar;

  /** Oldest first. */
  readonly months = input.required<readonly AnalyticsMonth[]>();
  /** Older months are still being read. */
  readonly loading = input.required<boolean>();

  protected readonly metric = signal<MonthlyMetric>('downloads');
  protected readonly asTable = signal(false);
  protected readonly metrics = computed<TabOption<MonthlyMetric>[]>(() =>
    METRICS.map((value) => ({
      value,
      // Three of them must fit on a phone.
      label: this.translator.translate(
        value === 'uniqueDownloads' ? 'analytics.tabs.uniqueDownloads' : `metrics.${value}`,
      ),
    })),
  );
  protected readonly metricLabel = computed(() =>
    this.translator.translate(`metrics.${this.metric()}`),
  );
  protected readonly points = computed(() => {
    const inProgress = this.translator.translate('analytics.trend.inProgress');
    const unknown = this.translator.translate(gapKey('tooFew'));
    return this.months().map((month): ChartPoint => {
      const label = this.formatter.month(month.year, month.month);
      return {
        label,
        title: label,
        value: this.valueOf(month),
        unknown,
        notes: month.inProgress ? [inProgress] : [],
      };
    });
  });

  private valueOf(month: AnalyticsMonth): number | null {
    const metric = this.metric();
    if (metric !== 'uniqueShare') {
      return month[metric];
    }
    return month.uniqueShare === null ? null : month.uniqueShare * 100;
  }
}
