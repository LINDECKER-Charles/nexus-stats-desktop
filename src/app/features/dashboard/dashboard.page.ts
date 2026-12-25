import { Component, computed, inject } from '@angular/core';
import type { ViewWillEnter } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';

import { DashboardStore } from '../../core/state/dashboard.store';
import { ErrorState } from '../../shared/error-state/error-state';
import { HistoryChart } from '../../shared/history-chart/history-chart';
import { NoMods } from '../../shared/no-mods/no-mods';
import { Page } from '../../shared/page/page';
import { AccountHero } from './account-hero/account-hero';
import { DailySummaryPanel } from './daily-summary/daily-summary-panel';
import { DashboardSkeleton } from './dashboard-skeleton';
import { RecentActivity } from './recent-activity/recent-activity';

@Component({
  selector: 'app-dashboard-page',
  imports: [
    AccountHero,
    DailySummaryPanel,
    DashboardSkeleton,
    ErrorState,
    HistoryChart,
    NoMods,
    Page,
    RecentActivity,
    TranslocoPipe,
  ],
  templateUrl: './dashboard.page.html',
  styleUrl: './dashboard.page.scss',
})
export class DashboardPage implements ViewWillEnter {
  protected readonly dashboard = inject(DashboardStore);

  protected readonly firstDay = computed(() => {
    const today = this.dashboard.data()?.today;
    return today?.day === today?.firstDay;
  });

  ionViewWillEnter(): void {
    void this.dashboard.load();
  }
}
