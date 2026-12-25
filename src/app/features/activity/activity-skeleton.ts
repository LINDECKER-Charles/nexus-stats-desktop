import { Component } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { Skeleton } from '../../shared/skeleton/skeleton';

@Component({
  selector: 'app-activity-skeleton',
  imports: [Skeleton, TranslocoPipe],
  template: `
    <span class="nsd-sr-only">{{ 'common.loading' | transloco }}</span>
    <app-skeleton class="day" width="96px" />
    <div class="rows">
      @for (row of rows; track row) {
        <div class="row">
          <app-skeleton width="32px" height="32px" round />
          <app-skeleton class="sentence" [width]="row + '%'" height="14px" />
          <app-skeleton class="time" width="56px" height="12px" />
        </div>
      }
    </div>
  `,
  styles: `
    .day {
      margin-bottom: 8px;
    }

    .rows {
      border-radius: var(--nsd-radius-sm);
      background: var(--nsd-surface-mid);
    }

    .row {
      display: flex;
      align-items: center;
      gap: 12px;
      padding: 12px 16px;

      + .row {
        border-top: 1px solid var(--nsd-stroke-weak);
      }
    }

    .sentence {
      flex: 0 1 auto;
    }

    .time {
      flex: none;
      margin-left: auto;
    }
  `,
  host: { 'aria-busy': 'true' },
})
export class ActivitySkeleton {
  protected readonly rows = [46, 58, 40, 62, 50, 44, 55, 48];
}
