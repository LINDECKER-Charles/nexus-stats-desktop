import { Component, computed, inject, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import type { ViewWillEnter } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiCalendarWeek, mdiDownload, mdiForum, mdiThumbUp } from '@mdi/js';

import { NearDatePipe } from '../../core/format/format.pipes';
import { DashboardStore } from '../../core/state/dashboard.store';
import { ModDetailStore } from '../../core/state/mod-detail.store';
import { ModVideosStore } from '../../core/state/mod-videos.store';
import { ModsStore } from '../../core/state/mods.store';
import { Button } from '../../shared/button/button';
import { ErrorState } from '../../shared/error-state/error-state';
import { HistoryChart } from '../../shared/history-chart/history-chart';
import { Page } from '../../shared/page/page';
import { StatTile } from '../../shared/stat-tile/stat-tile';
import { ModVideosPanel } from '../videos/mod-videos/mod-videos';
import { ModDetailSkeleton } from './mod-detail-skeleton';
import { ModEndorsements } from './mod-endorsements/mod-endorsements';
import { ModHero } from './mod-hero/mod-hero';

@Component({
  selector: 'app-mod-detail-page',
  imports: [
    Button,
    ErrorState,
    HistoryChart,
    ModDetailSkeleton,
    ModEndorsements,
    ModHero,
    ModVideosPanel,
    NearDatePipe,
    Page,
    RouterLink,
    StatTile,
    TranslocoPipe,
  ],
  templateUrl: './mod-detail.page.html',
  styleUrl: './mod-detail.page.scss',
})
export class ModDetailPage implements ViewWillEnter {
  protected readonly detail = inject(ModDetailStore);
  private readonly videos = inject(ModVideosStore);
  private readonly mods = inject(ModsStore);
  private readonly dashboard = inject(DashboardStore);
  /** Unknown when the dashboard was never opened. */
  protected readonly trackedSince = computed(() => this.dashboard.data()?.today.firstDay ?? null);
  protected readonly icons = {
    downloads: mdiDownload,
    endorsements: mdiThumbUp,
    posts: mdiForum,
    week: mdiCalendarWeek,
  };

  readonly uid = input.required<string>();

  ionViewWillEnter(): void {
    this.load();
    void this.videos.load(this.uid());
    // Says which of the other mods of a video still have a page here.
    void this.mods.load();
  }

  protected load(): void {
    void this.detail.load(this.uid());
  }
}
