import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiChartBar } from '@mdi/js';

import { FullNumberPipe } from '../../core/format/format.pipes';
import { Formatter } from '../../core/format/formatter';
import { Translator } from '../../core/i18n/translator';
import type { AccountDayPoint } from '../../core/ipc/bindings/AccountDayPoint';
import type { DayPoint } from '../../core/ipc/bindings/DayPoint';
import type { MonthPoint } from '../../core/ipc/bindings/MonthPoint';
import { ChartView } from '../chart-view/chart-view';
import { ChartViewToggle } from '../chart-view/chart-view-toggle';
import { EmptyState } from '../empty-state/empty-state';
import { Panel } from '../panel/panel';
import { type TabOption, Tabs } from '../tabs/tabs';
import {
  accountSeries,
  dailySeries,
  type HistoryMetric,
  type HistoryRange,
  isAccountMetric,
  metricsOf,
  monthlySeries,
  type PointLabels,
  seriesTotal,
} from './history-series';

const COLORS: Readonly<Record<HistoryMetric, string>> = {
  downloads: 'var(--nsd-chart-downloads)',
  uniqueDownloads: 'var(--nsd-chart-downloads)',
  endorsements: 'var(--nsd-chart-endorsements)',
  kudos: 'var(--nsd-chart-endorsements)',
  profileViews: 'var(--nsd-chart-views)',
};

/** Panel plotting daily gains, and monthly ones when the account provides them. */
@Component({
  selector: 'app-history-chart',
  imports: [ChartView, ChartViewToggle, EmptyState, FullNumberPipe, Panel, Tabs, TranslocoPipe],
  templateUrl: './history-chart.html',
  styleUrl: './history-chart.scss',
})
export class HistoryChart {
  private readonly formatter = inject(Formatter);
  private readonly translator = inject(Translator);
  protected readonly chartIcon = mdiChartBar;

  readonly heading = input.required<string>();
  readonly history = input.required<readonly DayPoint[]>();
  /** The same days for the counters of the account. None for a single mod. */
  readonly accountHistory = input<readonly AccountDayPoint[]>([]);
  readonly monthly = input<readonly MonthPoint[]>([]);
  /** First day the account was observed, `YYYY-MM-DD`; `null` when unknown. */
  readonly trackedSince = input<string | null>(null);

  protected readonly range = signal<HistoryRange>('days');
  private readonly offered = computed(() =>
    metricsOf(this.range(), this.accountHistory().length > 0),
  );
  protected readonly metric = linkedSignal<readonly HistoryMetric[], HistoryMetric>({
    source: this.offered,
    computation: (offered, previous) =>
      previous && offered.includes(previous.value) ? previous.value : 'downloads',
  });
  protected readonly asTable = signal(false);

  private readonly labels: PointLabels = {
    shortDay: (day) => this.formatter.shortDate(day),
    longDay: (day) => this.formatter.longDate(day),
    month: (year, month) => this.formatter.month(year, month),
  };

  protected readonly metrics = computed<TabOption<HistoryMetric>[]>(() =>
    this.offered().map((metric) => ({
      value: metric,
      // Four of them must fit on a phone.
      label: this.translator.translate(
        metric === 'profileViews' ? 'analytics.tabs.profileViews' : `metrics.${metric}`,
      ),
    })),
  );
  protected readonly ranges = computed<TabOption<HistoryRange>[]>(() => [
    {
      value: 'days',
      label: this.translator.translate('chart.days', { count: this.history().length }),
    },
    { value: 'months', label: this.translator.translate('chart.months') },
  ]);
  protected readonly points = computed(() => {
    const metric = this.metric();
    if (this.range() === 'months') {
      return monthlySeries(this.monthly(), metric, this.labels);
    }
    return isAccountMetric(metric)
      ? accountSeries(this.accountHistory(), metric, this.labels)
      : dailySeries(this.history(), metric, this.labels);
  });
  protected readonly total = computed(() => seriesTotal(this.points()));
  /**
   * On the first day of tracking there is no gain to plot yet, except for endorsements, which are
   * dated. Few observed days are not enough to
   * tell: the application may just have stayed closed for weeks.
   */
  protected readonly building = computed(
    () =>
      this.range() === 'days' &&
      this.metric() !== 'endorsements' &&
      this.trackedSince() !== null &&
      this.trackedSince() === this.history().at(-1)?.day,
  );
  protected readonly color = computed(() => COLORS[this.metric()]);
  protected readonly metricLabel = computed(() =>
    this.translator.translate(`metrics.${this.metric()}`),
  );
}
