import { Component } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { Skeleton } from '../../../shared/skeleton/skeleton';

@Component({
  selector: 'app-mods-grid-skeleton',
  imports: [Skeleton, TranslocoPipe],
  template: `
    <span class="nsd-sr-only">{{ 'common.loading' | transloco }}</span>
    <app-skeleton class="search" width="448px" height="36px" />
    <div class="grid">
      @for (card of cards; track card) {
        <div class="card">
          <app-skeleton class="picture" height="auto" />
          <div class="lines">
            <app-skeleton width="80%" height="20px" />
            <app-skeleton width="50%" height="12px" />
            <app-skeleton width="40%" height="12px" />
            <app-skeleton width="70%" height="12px" />
            <app-skeleton height="36px" />
          </div>
        </div>
      }
    </div>
  `,
  styleUrls: ['./mods-grid.scss', './mods-grid-skeleton.scss'],
  host: { 'aria-busy': 'true' },
})
export class ModsGridSkeleton {
  protected readonly cards = [0, 1, 2, 3, 4, 5, 6, 7];
}
