import { booleanAttribute, Component, computed, inject, input, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import {
  mdiCalendarBlank,
  mdiChevronDown,
  mdiDownload,
  mdiEye,
  mdiForum,
  mdiHeart,
  mdiInformation,
  mdiThumbUp,
  mdiTrendingUp,
} from '@mdi/js';

import { FullNumberPipe, LongDatePipe } from '../../../core/format/format.pipes';
import { PluralPipe } from '../../../core/i18n/plural.pipe';
import { Translator } from '../../../core/i18n/translator';
import type { DailySummary } from '../../../core/ipc/bindings/DailySummary';
import { Button } from '../../../shared/button/button';
import { Icon } from '../../../shared/icon/icon';
import { StatTile } from '../../../shared/stat-tile/stat-tile';
import { ModGains } from '../mod-gains/mod-gains';
import { QuietMods } from '../mod-gains/quiet-mods';
import { catchUpsOf, compareAccount, compareTotals, splitByActivity } from './day-breakdown';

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
  private readonly translator = inject(Translator);
  protected readonly icons = {
    downloads: mdiDownload,
    endorsements: mdiThumbUp,
    activeMods: mdiTrendingUp,
    kudos: mdiHeart,
    profileViews: mdiEye,
    posts: mdiForum,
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
  protected readonly accountChange = computed(() => compareAccount(this.summary()));
  protected readonly accountUnknown = computed(() => {
    const { day, firstDay } = this.summary();
    return day === firstDay ? this.translator.translate('analytics.unknown.firstReading') : '';
  });
  protected readonly catchUps = computed(() => catchUpsOf(this.summary()));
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
