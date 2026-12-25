import { Component } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { Panel } from '../../shared/panel/panel';
import { Skeleton } from '../../shared/skeleton/skeleton';

/** Keeps the real layout so that nothing moves when the data arrives. */
@Component({
  selector: 'app-dashboard-skeleton',
  imports: [Panel, Skeleton, TranslocoPipe],
  template: `
    <span class="nsd-sr-only">{{ 'common.loading' | transloco }}</span>
    <div class="hero">
      <app-skeleton width="72px" height="72px" round />
      <div class="hero__text">
        <app-skeleton width="220px" height="36px" />
        <app-skeleton width="160px" height="14px" />
      </div>
    </div>
    <div class="tiles">
      @for (tile of tiles; track tile) {
        <app-skeleton class="tile" height="100px" />
      }
    </div>
    <div class="layout">
      <app-panel>
        <app-skeleton class="heading" width="200px" height="28px" />
        @for (row of rows; track row) {
          <app-skeleton class="row" height="72px" />
        }
      </app-panel>
      <app-panel>
        <app-skeleton class="heading" width="160px" height="28px" />
        @for (row of rows; track row) {
          <app-skeleton class="row" height="44px" />
        }
      </app-panel>
    </div>
  `,
  styles: `
    .hero {
      display: flex;
      align-items: center;
      gap: 16px;
      margin: 8px 0 24px;
    }

    .hero__text {
      display: grid;
      gap: 8px;
    }

    .tiles {
      display: grid;
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 8px;
      margin-bottom: 24px;

      @media (width >= 1200px) {
        grid-template-columns: repeat(4, minmax(0, 1fr));
      }
    }

    .tile {
      border-radius: var(--nsd-radius-lg);
    }

    .layout {
      display: grid;
      gap: 24px;

      @media (width >= 1200px) {
        grid-template-columns: minmax(0, 1fr) 360px;
      }

      @media (width >= 1461px) {
        grid-template-columns: minmax(0, 1fr) 400px;
      }
    }

    .heading {
      margin-bottom: 20px;
    }

    .row + .row {
      margin-top: 12px;
    }
  `,
  host: { 'aria-busy': 'true' },
})
export class DashboardSkeleton {
  protected readonly tiles = [0, 1, 2, 3];
  protected readonly rows = [0, 1, 2, 3, 4];
}
