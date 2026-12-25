import { Component, computed, inject, viewChild } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';
import { NavigationSkipped, Router } from '@angular/router';
import type { ViewWillEnter } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiMagnify } from '@mdi/js';
import { filter } from 'rxjs';

import type { AnalyticsQuery } from '../../core/ipc/bindings/AnalyticsQuery';
import type { AnalyticsScope } from '../../core/ipc/bindings/AnalyticsScope';
import { AnalyticsStore } from '../../core/state/analytics.store';
import { ModsStore } from '../../core/state/mods.store';
import { Button } from '../../shared/button/button';
import { EmptyState } from '../../shared/empty-state/empty-state';
import { ErrorState } from '../../shared/error-state/error-state';
import { NoMods } from '../../shared/no-mods/no-mods';
import { Page } from '../../shared/page/page';
import { Panel } from '../../shared/panel/panel';
import { AccountCounters } from './account/account-counters';
import { MonthlyPanel } from './account/monthly-panel';
import { AnalyticsSkeleton } from './analytics-skeleton';
import { BreakdownPanel } from './breakdown/breakdown-panel';
import { CoverageNotes } from './coverage-notes';
import { EndorsersPanel } from './endorsers/endorsers-panel';
import { AnalyticsFilters } from './filters/analytics-filters';
import { ModsComparison } from './mods-comparison/mods-comparison';
import { ScopeHeading } from './scope-heading';
import { AnalyticsSummaryTiles } from './summary/analytics-summary';
import { TimingPanel } from './timing/timing-panel';
import { TrendPanel } from './trend/trend-panel';
import type { TrendMetric } from './trend/trend-series';
import { UpdatesPanel } from './updates/updates-panel';

const PATH = '/analytics';

/** Every figure of the application, over the period and for the mods chosen at the top. */
@Component({
  selector: 'app-analytics-page',
  imports: [
    AccountCounters,
    AnalyticsFilters,
    AnalyticsSkeleton,
    AnalyticsSummaryTiles,
    BreakdownPanel,
    Button,
    CoverageNotes,
    EmptyState,
    EndorsersPanel,
    ErrorState,
    ModsComparison,
    MonthlyPanel,
    NoMods,
    Page,
    Panel,
    ScopeHeading,
    TimingPanel,
    TranslocoPipe,
    TrendPanel,
    UpdatesPanel,
  ],
  templateUrl: './analytics.page.html',
  styleUrl: './analytics.page.scss',
})
export class AnalyticsPage implements ViewWillEnter {
  protected readonly analytics = inject(AnalyticsStore);
  /** Lists the games and mods to choose from. */
  private readonly mods = inject(ModsStore);
  private readonly router = inject(Router);
  private readonly page = viewChild(Page);
  private readonly heading = viewChild(ScopeHeading);
  protected readonly icons = { search: mdiMagnify };
  protected readonly metrics: readonly TrendMetric[] = ['downloads', 'endorsements'];
  protected readonly hasNoMods = computed(
    () =>
      this.analytics.data()?.mods.length === 0 &&
      this.analytics.query().scope.type === 'all' &&
      !this.analytics.loading(),
  );

  constructor() {
    // The menu entry of the page on screen: the router has nowhere to go.
    this.router.events
      .pipe(
        filter((event) => event instanceof NavigationSkipped && event.url === PATH),
        takeUntilDestroyed(),
      )
      .subscribe(() => {
        this.showAll();
      });
  }

  ionViewWillEnter(): void {
    void this.mods.load();
    // The outlet binds the parameters of a page it kept alive after this hook: read the address.
    const uid = this.router.parseUrl(this.router.url).queryParamMap.get('mod');
    if (uid) {
      void this.open(uid);
      // Consumed, so that coming back to this page opens it on the whole account.
      void this.router.navigate([PATH], { replaceUrl: true });
    } else if (this.isGoingBack()) {
      void this.analytics.load();
    } else {
      this.update({ scope: { type: 'all' } });
    }
  }

  protected analyse(uid: string): void {
    this.changeScope({ type: 'mods', uids: [uid] });
  }

  protected showAll(): void {
    this.changeScope({ type: 'all' });
  }

  protected update(changes: Partial<AnalyticsQuery>): void {
    void this.analytics.update(changes);
  }

  /** What was clicked is about to disappear: the focus moves to what it changed. */
  private changeScope(scope: AnalyticsScope): void {
    this.update({ scope });
    this.heading()?.focus();
    void this.page()?.scrollToTop();
  }

  /** An address may name a mod that this account does not have. */
  private async open(uid: string): Promise<void> {
    const scope: AnalyticsScope = { type: 'mods', uids: [uid] };
    await this.analytics.update({ scope });
    if (this.analytics.query().scope === scope && this.analytics.data()?.mods.length === 0) {
      this.update({ scope: { type: 'all' } });
    }
  }

  /** Back from the page of a mod, the choice still holds. From the menu, it starts again. */
  private isGoingBack(): boolean {
    const navigation = this.router.currentNavigation() ?? this.router.lastSuccessfulNavigation();
    return navigation?.trigger === 'popstate';
  }
}
