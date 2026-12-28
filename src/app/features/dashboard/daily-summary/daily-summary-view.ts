import { booleanAttribute, Component, computed, inject, input, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiChevronDown, mdiInformation } from '@mdi/js';

import { FullNumberPipe } from '../../../core/format/format.pipes';
import { PluralPipe } from '../../../core/i18n/plural.pipe';
import type { DailySummary } from '../../../core/ipc/bindings/DailySummary';
import { POSTS_SHOWN } from '../../../core/state/posts-shown';
import { Button } from '../../../shared/button/button';
import { Icon } from '../../../shared/icon/icon';
import { ModGains } from '../mod-gains/mod-gains';
import { QuietMods } from '../mod-gains/quiet-mods';
import { nexusBand } from './bands/nexus-band';
import { platformBand } from './bands/platform-band';
import { SummaryBandView } from './bands/summary-band';
import { splitByActivity } from './day-breakdown';

const RANKED_AT_FIRST = 5;

/**
 * One band per source of figures, Nexus Mods first, then the mods ranked by what they gained.
 * Platforms are never added together.
 */
@Component({
  selector: 'app-daily-summary-view',
  imports: [
    Button,
    FullNumberPipe,
    Icon,
    ModGains,
    PluralPipe,
    QuietMods,
    SummaryBandView,
    TranslocoPipe,
  ],
  templateUrl: './daily-summary-view.html',
  styleUrl: './daily-summary-view.scss',
})
export class DailySummaryView {
  protected readonly icons = { info: mdiInformation, expand: mdiChevronDown };

  readonly summary = input.required<DailySummary>();
  /** Explains why there is no download gain yet. */
  readonly firstDay = input(false, { transform: booleanAttribute });

  private readonly postsShown = inject(POSTS_SHOWN);
  private readonly expanded = signal(false);
  private readonly breakdown = computed(() => splitByActivity(this.summary().mods));
  protected readonly bands = computed(() => {
    const summary = this.summary();
    const { day, lastDay, platforms } = summary;
    return [
      nexusBand(summary, this.postsShown),
      ...platforms.map((figures) => platformBand(figures, day, lastDay)),
    ];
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
