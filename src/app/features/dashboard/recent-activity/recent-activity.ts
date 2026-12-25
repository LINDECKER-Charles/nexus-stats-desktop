import { Component, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import { IonRouterLinkWithHref } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiHistory } from '@mdi/js';

import type { ActivityItem } from '../../../core/ipc/bindings/ActivityItem';
import { ActivityRow } from '../../../shared/activity-row/activity-row';
import { EmptyState } from '../../../shared/empty-state/empty-state';
import { Panel } from '../../../shared/panel/panel';

@Component({
  selector: 'app-recent-activity',
  imports: [ActivityRow, EmptyState, IonRouterLinkWithHref, Panel, RouterLink, TranslocoPipe],
  template: `
    <app-panel [heading]="'dashboard.recentActivity' | transloco">
      <a panelActions class="nsd-link nsd-semibold" routerLink="/activity" routerDirection="root">{{
        'common.seeAll' | transloco
      }}</a>
      @if (items().length > 0) {
        <ul class="list">
          @for (item of items(); track item.id) {
            <li><app-activity-row [item]="item" /></li>
          }
        </ul>
      } @else {
        <app-empty-state
          compact
          [icon]="emptyIcon"
          [heading]="'empty.activity.title' | transloco"
          [message]="'empty.activity.message' | transloco"
        />
      }
    </app-panel>
  `,
  styles: `
    :host {
      display: block;
      min-width: 0;
    }

    .list {
      margin: 0 -8px;
    }

    li + li {
      border-top: 1px solid var(--nsd-stroke-weak);
    }
  `,
})
export class RecentActivity {
  protected readonly emptyIcon = mdiHistory;

  readonly items = input.required<readonly ActivityItem[]>();
}
