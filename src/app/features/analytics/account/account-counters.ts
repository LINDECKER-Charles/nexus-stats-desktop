import { Component, computed, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiAccountArrowDown, mdiEye, mdiHeart } from '@mdi/js';

import { ShortDatePipe } from '../../../core/format/format.pipes';
import type { AccountAnalytics } from '../../../core/ipc/bindings/AccountAnalytics';
import type { AnalyticsSeries } from '../../../core/ipc/bindings/AnalyticsSeries';
import { StatTile } from '../../../shared/stat-tile/stat-tile';
import { FigureChange } from '../figure-change';
import { TrendPanel } from '../trend/trend-panel';

const COUNTERS = [
  { key: 'uniqueDownloads', icon: mdiAccountArrowDown },
  { key: 'kudos', icon: mdiHeart },
  { key: 'profileViews', icon: mdiEye },
] as const;

/** Counters that Nexus Mods only publishes for the whole account, over the period. */
@Component({
  selector: 'app-account-counters',
  imports: [FigureChange, ShortDatePipe, StatTile, TranslocoPipe, TrendPanel],
  template: `
    <div class="tiles">
      @for (counter of counters(); track counter.key) {
        <app-stat-tile
          [label]="'metrics.' + counter.key | transloco"
          [icon]="counter.icon"
          [value]="counter.total"
          [delta]="counter.gained.value"
          [deltaLabel]="'analytics.account.gained' | transloco"
        >
          @if (counter.from; as day) {
            <span class="from">
              {{ 'analytics.mods.knownSince' | transloco: { date: (day | shortDate) } }}
            </span>
          }
          <app-figure-change [figure]="counter.gained" />
        </app-stat-tile>
      }
    </div>
    <app-trend-panel
      [heading]="'analytics.account.counters' | transloco"
      [series]="series()"
      [metrics]="metrics"
    />
  `,
  styles: `
    :host {
      display: grid;
      gap: 8px;
      min-width: 0;
    }

    .from {
      color: var(--nsd-text-moderate);
      font-size: 12px;
      line-height: 16px;
    }

    .tiles {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(212px, 1fr));
      gap: 8px;
    }
  `,
})
export class AccountCounters {
  protected readonly metrics = COUNTERS.map(({ key }) => key);

  readonly account = input.required<AccountAnalytics>();
  readonly series = input.required<readonly AnalyticsSeries[]>();

  protected readonly counters = computed(() =>
    COUNTERS.map(({ key, icon }) => ({ key, icon, ...this.account()[key] })),
  );
}
