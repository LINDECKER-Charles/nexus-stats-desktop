import { Component, computed, inject, input, linkedSignal, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiChartBar } from '@mdi/js';

import { Formatter } from '../../../core/format/formatter';
import type { TranslationKey } from '../../../core/i18n/translation-key';
import { Translator } from '../../../core/i18n/translator';
import type { AnalyticsSeries } from '../../../core/ipc/bindings/AnalyticsSeries';
import type { Granularity } from '../../../core/ipc/bindings/Granularity';
import type { ModEvent } from '../../../core/ipc/bindings/ModEvent';
import { ChartView } from '../../../shared/chart-view/chart-view';
import { ChartViewToggle } from '../../../shared/chart-view/chart-view-toggle';
import { EmptyState } from '../../../shared/empty-state/empty-state';
import { Panel } from '../../../shared/panel/panel';
import { type TabOption, Tabs } from '../../../shared/tabs/tabs';
import { trendLabels } from './trend-labels';
import { type TrendMetric, type TrendMode, trendPoints } from './trend-series';

const COLORS: Readonly<Record<TrendMetric, string>> = {
  downloads: 'var(--nsd-chart-downloads)',
  endorsements: 'var(--nsd-chart-endorsements)',
  uniqueDownloads: 'var(--nsd-chart-downloads)',
  kudos: 'var(--nsd-chart-endorsements)',
  profileViews: 'var(--nsd-chart-views)',
};

/** One counter at a time, by day, week or month, as gains or added up. */
@Component({
  selector: 'app-trend-panel',
  imports: [ChartView, ChartViewToggle, EmptyState, Panel, Tabs, TranslocoPipe],
  templateUrl: './trend-panel.html',
  styleUrl: './trend-panel.scss',
})
export class TrendPanel {
  private readonly formatter = inject(Formatter);
  private readonly translator = inject(Translator);
  protected readonly icon = mdiChartBar;

  readonly heading = input.required<string>();
  /** Finest granularity first. */
  readonly series = input.required<readonly AnalyticsSeries[]>();
  readonly metrics = input.required<readonly TrendMetric[]>();
  readonly events = input<readonly ModEvent[]>([]);

  protected readonly metric = linkedSignal<readonly TrendMetric[], TrendMetric>({
    source: this.metrics,
    computation: (metrics) => metrics[0] ?? 'downloads',
  });
  protected readonly mode = signal<TrendMode>('gain');
  protected readonly asTable = signal(false);
  private readonly offered = computed(() => this.series().map((item) => item.granularity), {
    equal: (left, right) => left.join() === right.join(),
  });
  /** Kept from one period to the next as long as it suits the new one. */
  protected readonly granularity = linkedSignal<readonly Granularity[], Granularity>({
    source: this.offered,
    computation: (offered, previous) =>
      previous && offered.includes(previous.value) ? previous.value : (offered[0] ?? 'day'),
  });

  protected readonly metricOptions = computed<TabOption<TrendMetric>[]>(() =>
    this.metrics().map((value) => ({
      value,
      // Three of them must fit on a phone.
      label: this.translator.translate(
        value === 'profileViews' ? 'analytics.tabs.profileViews' : `metrics.${value}`,
      ),
    })),
  );
  protected readonly granularityOptions = computed<TabOption<Granularity>[]>(() =>
    this.offered().map((value) => ({
      value,
      label: this.translator.translate(`analytics.granularity.${value}`),
    })),
  );
  protected readonly modeOptions = computed<TabOption<TrendMode>[]>(() =>
    (['gain', 'total'] as const).map((value) => ({
      value,
      label: this.translator.translate(`analytics.trend.${value}`),
    })),
  );
  protected readonly metricLabel = computed(() =>
    this.translator.translate(`metrics.${this.metric()}`),
  );
  protected readonly color = computed(() => COLORS[this.metric()]);
  private readonly current = computed(() =>
    this.series().find((item) => item.granularity === this.granularity()),
  );
  protected readonly points = computed(() => {
    const series = this.current();
    return series
      ? trendPoints(series, this.metric(), this.mode(), this.events(), this.labels())
      : [];
  });
  protected readonly nothingKnown = computed(() =>
    this.points().every((point) => point.value === null),
  );
  /** Why nothing is known, and what to do about it when something can be done. */
  protected readonly nothing = computed<{ heading: TranslationKey; message: TranslationKey }>(
    () => {
      const last = this.current()?.points.at(-1);
      const reason = last?.[this.metric()].unknown ?? 'notObserved';
      if (reason === 'firstReading') {
        return { heading: 'empty.history.title', message: 'empty.history.message' };
      }
      const isPast = last?.inProgress === false && reason !== 'withdrawn';
      return {
        heading: 'empty.analyticsTrend.title',
        message: isPast ? 'empty.analyticsTrend.message' : `analytics.unknown.${reason}`,
      };
    },
  );

  private readonly labels = computed(() => trendLabels(this.formatter, this.translator));
}
