import {
  booleanAttribute,
  Component,
  computed,
  effect,
  inject,
  input,
  linkedSignal,
  signal,
  untracked,
} from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiChevronLeft, mdiChevronRight } from '@mdi/js';

import { LongDatePipe } from '../../../core/format/format.pipes';
import { addDays } from '../../../core/format/local-day';
import type { DailySummary } from '../../../core/ipc/bindings/DailySummary';
import { DailySummaryStore } from '../../../core/state/daily-summary.store';
import { Button } from '../../../shared/button/button';
import { ErrorState } from '../../../shared/error-state/error-state';
import { Icon } from '../../../shared/icon/icon';
import { Panel } from '../../../shared/panel/panel';
import { DailySummaryView } from './daily-summary-view';
import { dayNavigation } from './day-navigation';

/** Lets the user browse the days and shows what each mod did. */
@Component({
  selector: 'app-daily-summary-panel',
  imports: [Button, DailySummaryView, ErrorState, Icon, LongDatePipe, Panel, TranslocoPipe],
  templateUrl: './daily-summary-panel.html',
  styleUrl: './daily-summary-panel.scss',
})
export class DailySummaryPanel {
  protected readonly summary = inject(DailySummaryStore);
  protected readonly icons = { previous: mdiChevronLeft, next: mdiChevronRight };

  /** Summary of the current day, shown until the requested one is loaded. */
  readonly latest = input.required<DailySummary>();
  readonly firstDay = input(false, { transform: booleanAttribute });

  /** Whether the user stays on the latest day, and must be taken to the next one at midnight. */
  private readonly followsToday = signal(true);
  protected readonly today = computed(() => this.latest().day);
  /** Last summary received: it stays on screen while another day is loading. */
  protected readonly shown = linkedSignal<DailySummary | null, DailySummary>({
    source: this.summary.data,
    computation: (data, previous) => data ?? previous?.value ?? untracked(this.latest),
  });
  protected readonly navigation = computed(() => dayNavigation(this.summary.day(), this.shown()));
  protected readonly relativeDay = computed(() => {
    switch (this.summary.day()) {
      case this.today():
        return 'common.today';
      case addDays(this.today(), -1):
        return 'common.yesterday';
      default:
        return null;
    }
  });

  constructor() {
    effect(() => {
      const today = this.today();
      if (untracked(this.followsToday)) {
        void this.summary.load(today);
      }
    });
  }

  protected goTo(day: string | null): void {
    if (day === null) {
      return;
    }
    this.followsToday.set(day === this.today());
    void this.summary.load(day);
  }
}
