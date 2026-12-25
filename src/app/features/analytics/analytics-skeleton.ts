import { Component } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { Skeleton } from '../../shared/skeleton/skeleton';

@Component({
  selector: 'app-analytics-skeleton',
  imports: [Skeleton, TranslocoPipe],
  template: `
    <span class="nsd-sr-only">{{ 'common.loading' | transloco }}</span>
    <app-skeleton width="420px" height="28px" />
    <div class="tiles">
      @for (tile of tiles; track tile) {
        <app-skeleton height="112px" />
      }
    </div>
    <app-skeleton height="420px" />
    <app-skeleton height="480px" />
  `,
  styles: `
    :host {
      display: grid;
      gap: 24px;
    }

    .tiles {
      display: grid;
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 8px;

      @media (width >= 1200px) {
        grid-template-columns: repeat(5, minmax(0, 1fr));
      }
    }
  `,
  host: { 'aria-busy': 'true' },
})
export class AnalyticsSkeleton {
  protected readonly tiles = [0, 1, 2, 3, 4];
}
