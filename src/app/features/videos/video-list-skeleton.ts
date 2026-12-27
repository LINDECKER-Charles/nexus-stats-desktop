import { Component } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { Panel } from '../../shared/panel/panel';
import { Skeleton } from '../../shared/skeleton/skeleton';

@Component({
  selector: 'app-video-list-skeleton',
  imports: [Panel, Skeleton, TranslocoPipe],
  template: `
    <app-panel aria-busy="true">
      <span class="nsd-sr-only">{{ 'common.loading' | transloco }}</span>
      @for (width of rows; track width) {
        <div class="row">
          <app-skeleton width="96px" height="54px" />
          <div class="lines">
            <app-skeleton [width]="width + '%'" height="14px" />
            <app-skeleton width="96px" height="12px" />
          </div>
        </div>
      }
    </app-panel>
  `,
  styles: `
    .row {
      display: flex;
      gap: 16px;
      padding: 12px 0;
    }

    .row + .row {
      border-top: 1px solid var(--nsd-stroke-weak);
    }

    .lines {
      display: grid;
      flex: 1;
      align-content: center;
      gap: 8px;
    }
  `,
})
export class VideoListSkeleton {
  protected readonly rows = [58, 44, 66, 50];
}
