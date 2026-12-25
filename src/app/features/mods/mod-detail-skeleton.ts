import { Component } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { Skeleton } from '../../shared/skeleton/skeleton';

@Component({
  selector: 'app-mod-detail-skeleton',
  imports: [Skeleton, TranslocoPipe],
  template: `
    <span class="nsd-sr-only">{{ 'common.loading' | transloco }}</span>
    <div class="hero">
      <app-skeleton class="picture" height="auto" />
      <div class="lines">
        <app-skeleton width="140px" height="14px" />
        <app-skeleton width="80%" height="36px" />
        <app-skeleton width="260px" height="14px" />
        <app-skeleton width="320px" height="36px" />
      </div>
    </div>
    <div class="tiles">
      @for (tile of tiles; track tile) {
        <app-skeleton height="100px" />
      }
    </div>
    <app-skeleton height="440px" />
  `,
  styles: `
    .hero {
      display: grid;
      gap: 24px;
      margin: 8px 0 24px;

      @media (width >= 768px) {
        grid-template-columns: 320px minmax(0, 1fr);
        align-items: center;
      }
    }

    .picture {
      aspect-ratio: 16 / 9;
    }

    .lines {
      display: grid;
      gap: 12px;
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
  `,
  host: { 'aria-busy': 'true' },
})
export class ModDetailSkeleton {
  protected readonly tiles = [0, 1, 2, 3];
}
