import { Component, computed, inject, signal } from '@angular/core';
import type { ViewWillEnter } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiCheckAll, mdiHistory } from '@mdi/js';

import { Clock } from '../../core/format/clock';
import { LongDatePipe, RelativeTimePipe } from '../../core/format/format.pipes';
import { toLocalDay } from '../../core/format/local-day';
import { Translator } from '../../core/i18n/translator';
import type { ActivityFilter } from '../../core/ipc/bindings/ActivityFilter';
import type { ActivityItem } from '../../core/ipc/bindings/ActivityItem';
import { ActivityStore } from '../../core/state/activity.store';
import { SessionStore } from '../../core/state/session.store';
import { SyncStore } from '../../core/state/sync.store';
import { activitySubject } from '../../shared/activity-row/activity-presentation';
import { ActivityRow } from '../../shared/activity-row/activity-row';
import { Button } from '../../shared/button/button';
import { EmptyState } from '../../shared/empty-state/empty-state';
import { ErrorState } from '../../shared/error-state/error-state';
import { Icon } from '../../shared/icon/icon';
import { PageHeader } from '../../shared/page-header/page-header';
import { Page } from '../../shared/page/page';
import { Panel } from '../../shared/panel/panel';
import { type TabOption, Tabs } from '../../shared/tabs/tabs';
import { Toasts } from '../../shared/toast/toasts';
import { ActivitySkeleton } from './activity-skeleton';
import { groupByDay } from './group-by-day';
import { NearEnd } from './near-end';
import { RowTarget } from './row-target';

const FILTERS: readonly ActivityFilter[] = ['all', 'endorsements', 'mods', 'videos', 'alerts'];

@Component({
  selector: 'app-activity-page',
  imports: [
    ActivityRow,
    ActivitySkeleton,
    Button,
    EmptyState,
    ErrorState,
    Icon,
    LongDatePipe,
    NearEnd,
    Page,
    PageHeader,
    Panel,
    RelativeTimePipe,
    RowTarget,
    Tabs,
    TranslocoPipe,
  ],
  templateUrl: './activity.page.html',
  styleUrl: './activity.page.scss',
})
export class ActivityPage implements ViewWillEnter {
  private readonly translator = inject(Translator);
  private readonly toasts = inject(Toasts);
  private readonly clock = inject(Clock);
  protected readonly store = inject(ActivityStore);
  protected readonly sync = inject(SyncStore);
  protected readonly unread = inject(SessionStore).unread;
  protected readonly icons = { read: mdiCheckAll, empty: mdiHistory };

  protected readonly routeOf = (item: ActivityItem) => activitySubject(item).route;
  protected readonly marking = signal(false);
  protected readonly filters = computed<TabOption<ActivityFilter>[]>(() =>
    FILTERS.map((value) => ({
      value,
      label: this.translator.translate(`activity.filters.${value}`),
    })),
  );
  private readonly today = computed(() => toLocalDay(new Date(this.clock.now())));
  protected readonly days = computed(() => groupByDay(this.store.items(), this.today()));
  /** After a failure only the user may insist, or the list would retry without end. */
  protected readonly canLoadAlone = computed(
    () => !this.store.loadingMore() && this.store.loadMoreError() === null,
  );

  ionViewWillEnter(): void {
    void this.store.load();
  }

  protected async markAllRead(): Promise<void> {
    const toasts = this.toasts.ofProfile();
    this.marking.set(true);
    try {
      await this.store.markAllRead();
    } catch (error) {
      toasts.showError(error);
    } finally {
      this.marking.set(false);
    }
  }
}
