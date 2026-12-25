import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiChartBar, mdiTable } from '@mdi/js';

import { FullNumberPipe } from '../../core/format/format.pipes';
import { Formatter } from '../../core/format/formatter';
import { Translator } from '../../core/i18n/translator';
import type { DayPoint } from '../../core/ipc/bindings/DayPoint';
import type { MonthPoint } from '../../core/ipc/bindings/MonthPoint';
import { BarChart } from '../bar-chart/bar-chart';
import { Button } from '../button/button';
import { EmptyState } from '../empty-state/empty-state';
import { Icon } from '../icon/icon';
import { Panel } from '../panel/panel';
import { type TabOption, Tabs } from '../tabs/tabs';
import { Tooltip } from '../tooltip/tooltip';
import {
  dailySeries,
  type HistoryMetric,
  type HistoryRange,
  METRICS_BY_RANGE,
  monthlySeries,
  type PointLabels,
  seriesTotal,
} from './history-series';

const COLORS: Readonly<Record<HistoryMetric, string>> = {
  downloads: 'var(--nsd-chart-downloads)',
  uniqueDownloads: 'var(--nsd-chart-downloads)',
  endorsements: 'var(--nsd-chart-endorsements)',
};

/** Panel plotting daily gains, and monthly ones when the account provides them. */
@Component({
  selector: 'app-history-chart',
  imports: [
    BarChart,
    Button,
    EmptyState,
    FullNumberPipe,
    Icon,
    Panel,
    Tabs,
    Tooltip,
    TranslocoPipe,
  ],
  templateUrl: './history-chart.html',
  styleUrl: './history-chart.scss',
})
export class HistoryChart {
  private readonly formatter = inject(Formatter);
  private readonly translator = inject(Translator);
  protected readonly icons = { chart: mdiChartBar, table: mdiTable };

  readonly heading = input.required<string>();
  readonly history = input.required<readonly DayPoint[]>();
  readonly monthly = input<readonly MonthPoint[]>([]);
  /** First day the account was observed, `YYYY-MM-DD`; `null` when unknown. */
  readonly trackedSince = input<string | null>(null);

  protected readonly range = signal<HistoryRange>('days');
  protected readonly metric = linkedSignal<HistoryRange, HistoryMetric>({
    source: this.range,
    computation: (range, previous) =>
      previous && METRICS_BY_RANGE[range].includes(previous.value) ? previous.value : 'downloads',
  });
  protected readonly asTable = signal(false);

  private readonly labels: PointLabels = {
    shortDay: (day) => this.formatter.shortDate(day),
    longDay: (day) => this.formatter.longDate(day),
    month: (year, month) => this.formatter.month(year, month),
  };

  protected readonly metrics = computed<TabOption<HistoryMetric>[]>(() =>
    METRICS_BY_RANGE[this.range()].map((metric) => ({
      value: metric,
      label: this.translator.translate(`metrics.${metric}`),
    })),
  );
  protected readonly ranges = computed<TabOption<HistoryRange>[]>(() => [
    {
      value: 'days',
      label: this.translator.translate('chart.days', { count: this.history().length }),
    },
    { value: 'months', label: this.translator.translate('chart.months') },
  ]);
  protected readonly points = computed(() =>
    this.range() === 'days'
      ? dailySeries(this.history(), this.metric(), this.labels)
      : monthlySeries(this.monthly(), this.metric(), this.labels),
  );
  protected readonly newestFirst = computed(() => this.points().toReversed());
  protected readonly total = computed(() => seriesTotal(this.points()));
  /**
   * On the first day of tracking there is no gain to plot yet. Few observed days are not enough to
   * tell: the application may just have stayed closed for weeks.
   */
  protected readonly building = computed(
    () =>
      this.range() === 'days' &&
      this.metric() === 'downloads' &&
      this.trackedSince() !== null &&
      this.trackedSince() === this.history().at(-1)?.day,
  );
  protected readonly color = computed(() => COLORS[this.metric()]);
  protected readonly metricLabel = computed(() =>
    this.translator.translate(`metrics.${this.metric()}`),
  );
}
