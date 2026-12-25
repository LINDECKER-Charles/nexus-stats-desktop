import { booleanAttribute, Component, computed, input, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import {
  mdiCalendarBlank,
  mdiChevronDown,
  mdiDownload,
  mdiInformation,
  mdiThumbUp,
  mdiTrendingUp,
} from '@mdi/js';

import { FullNumberPipe, LongDatePipe } from '../../../core/format/format.pipes';
import { PluralPipe } from '../../../core/i18n/plural.pipe';
import type { DailySummary } from '../../../core/ipc/bindings/DailySummary';
import { Button } from '../../../shared/button/button';
import { Icon } from '../../../shared/icon/icon';
import { StatTile } from '../../../shared/stat-tile/stat-tile';
import { ModGains } from '../mod-gains/mod-gains';
import { QuietMods } from '../mod-gains/quiet-mods';
import { compareTotals, splitByActivity } from './day-breakdown';

const RANKED_AT_FIRST = 5;

/** Totals of a day against the day before, then the mods ranked by what they gained. */
@Component({
  selector: 'app-daily-summary-view',
  imports: [
    Button,
    FullNumberPipe,
    Icon,
    LongDatePipe,
    ModGains,
    PluralPipe,
    QuietMods,
    StatTile,
    TranslocoPipe,
  ],
  templateUrl: './daily-summary-view.html',
  styleUrl: './daily-summary-view.scss',
})
export class DailySummaryView {
  protected readonly icons = {
    downloads: mdiDownload,
    endorsements: mdiThumbUp,
    activeMods: mdiTrendingUp,
    since: mdiCalendarBlank,
    info: mdiInformation,
    expand: mdiChevronDown,
  };

  readonly summary = input.required<DailySummary>();
  /** Explains why there is no download gain yet. */
  readonly firstDay = input(false, { transform: booleanAttribute });

  private readonly expanded = signal(false);
  private readonly breakdown = computed(() => splitByActivity(this.summary().mods));
  protected readonly change = computed(() => compareTotals(this.summary()));
  protected readonly caption = computed(() => {
    const { observed, day, lastDay } = this.summary();
    if (!observed) {
      return day === lastDay ? 'summary.notObservedYet' : 'summary.notObserved';
    }
    return this.change() ? 'summary.versusPrevious' : 'summary.noPrevious';
  });
  protected readonly quiet = computed(() => this.breakdown().quiet);
  protected readonly ranked = computed(() =>
    this.expanded() ? this.breakdown().active : this.breakdown().active.slice(0, RANKED_AT_FIRST),
  );
  protected readonly hiddenCount = computed(
    () => this.breakdown().active.length - this.ranked().length,
  );

  protected showAll(): void {
    this.expanded.set(true);
  }
}
