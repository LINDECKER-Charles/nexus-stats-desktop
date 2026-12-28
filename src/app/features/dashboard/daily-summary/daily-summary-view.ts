import { booleanAttribute, Component, computed, inject, input, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiChevronDown, mdiInformation } from '@mdi/js';

import { FullNumberPipe } from '../../../core/format/format.pipes';
import { PluralPipe } from '../../../core/i18n/plural.pipe';
import type { DailySummary } from '../../../core/ipc/bindings/DailySummary';
import { POSTS_SHOWN } from '../../../core/state/posts-shown';
import { Button } from '../../../shared/button/button';
import { Icon } from '../../../shared/icon/icon';
import { Tabs } from '../../../shared/tabs/tabs';
import { ModGains } from '../mod-gains/mod-gains';
import { QuietMods } from '../mod-gains/quiet-mods';
import { nexusBand } from './bands/nexus-band';
import { SummaryBandView } from './bands/summary-band';
import { DailyVideos } from './daily-videos';
import { splitByActivity } from './day-breakdown';

const RANKED_AT_FIRST = 5;

@Component({
  selector: 'app-daily-summary-view',
  imports: [
    Button,
    Tabs,
    DailyVideos,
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

  protected readonly section = signal<'mods' | 'videos'>('mods');
  private readonly postsShown = inject(POSTS_SHOWN);
  private readonly expanded = signal(false);
  private readonly breakdown = computed(() => splitByActivity(this.summary().mods));
  protected readonly nexus = computed(() => nexusBand(this.summary(), this.postsShown));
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
