import { Component, computed, inject, input, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiClockOutline } from '@mdi/js';

import { Formatter } from '../../../core/format/formatter';
import type { EndorsementTiming } from '../../../core/ipc/bindings/EndorsementTiming';
import type { ChartPoint } from '../../../shared/bar-chart/chart-point';
import { ChartView } from '../../../shared/chart-view/chart-view';
import { ChartViewToggle } from '../../../shared/chart-view/chart-view-toggle';
import { EmptyState } from '../../../shared/empty-state/empty-state';
import { Panel } from '../../../shared/panel/panel';

/**
 * On which days and at what time endorsements are given. Two separate charts rather than a grid of
 * 168 cells, which stays empty for most accounts.
 */
@Component({
  selector: 'app-timing-panel',
  imports: [ChartView, ChartViewToggle, EmptyState, Panel, TranslocoPipe],
  template: `
    <app-panel [heading]="'analytics.timing.title' | transloco">
      <app-chart-view-toggle panelActions [(asTable)]="asTable" />
      @if (total() === 0) {
        <app-empty-state
          compact
          [icon]="icon"
          [heading]="
            (timing().weekdays ? 'modDetail.noEndorsements' : 'analytics.unknown.notCovered')
              | transloco
          "
        />
      } @else {
        @if (!timing().significant) {
          <p class="nsd-body-sm nsd-subdued">{{ 'analytics.timing.tooFew' | transloco }}</p>
        }
        <h3 class="nsd-title-xs">{{ 'analytics.timing.weekday' | transloco }}</h3>
        <app-chart-view
          color="var(--nsd-chart-endorsements)"
          [points]="weekdays()"
          [asTable]="asTable()"
          [label]="'analytics.timing.weekday' | transloco"
          [rowHeading]="'chart.day' | transloco"
          [valueHeading]="'metrics.endorsements' | transloco"
        />
        <h3 class="nsd-title-xs">{{ 'analytics.timing.hour' | transloco }}</h3>
        <app-chart-view
          color="var(--nsd-chart-endorsements)"
          [points]="hours()"
          [asTable]="asTable()"
          [label]="'analytics.timing.hour' | transloco"
          [rowHeading]="'analytics.timing.hourColumn' | transloco"
          [valueHeading]="'metrics.endorsements' | transloco"
        />
      }
    </app-panel>
  `,
  styles: `
    :host {
      --nsd-chart-height: 120px;

      display: block;
      min-width: 0;
    }

    h3 {
      margin: 16px 0 8px;
      color: var(--nsd-text-subdued);

      &:first-of-type {
        margin-top: 8px;
      }
    }
  `,
})
export class TimingPanel {
  private readonly formatter = inject(Formatter);
  protected readonly icon = mdiClockOutline;
  protected readonly asTable = signal(false);

  readonly timing = input.required<EndorsementTiming>();

  protected readonly total = computed(() =>
    (this.timing().weekdays ?? []).reduce((sum, count) => sum + count, 0),
  );
  protected readonly weekdays = computed(() =>
    (this.timing().weekdays ?? []).map((value, index): ChartPoint => ({
      label: this.formatter.weekday(index, 'short'),
      title: this.formatter.weekday(index, 'long'),
      value,
    })),
  );
  protected readonly hours = computed(() =>
    (this.timing().hours ?? []).map((value, hour): ChartPoint => {
      const label = this.formatter.hour(hour);
      return { label, title: label, value };
    }),
  );
}
