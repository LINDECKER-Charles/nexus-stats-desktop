import { Component, computed, inject, input, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiChartBar } from '@mdi/js';

import { FullNumberPipe, PercentPipe } from '../../../core/format/format.pipes';
import { PluralPipe } from '../../../core/i18n/plural.pipe';
import { Translator } from '../../../core/i18n/translator';
import type { Breakdown } from '../../../core/ipc/bindings/Breakdown';
import type { BreakdownDimension } from '../../../core/ipc/bindings/BreakdownDimension';
import type { BreakdownMeasure } from '../../../core/ipc/bindings/BreakdownMeasure';
import { EmptyState } from '../../../shared/empty-state/empty-state';
import { Panel } from '../../../shared/panel/panel';
import { SelectMenu, type SelectOption } from '../../../shared/select-menu/select-menu';
import { type TabOption, Tabs } from '../../../shared/tabs/tabs';

const DIMENSIONS: readonly BreakdownDimension[] = ['mod', 'game', 'category'];
const MEASURES: readonly BreakdownMeasure[] = [
  'downloadsGained',
  'endorsementsGained',
  'downloadsTotal',
];

/** Which mods, games or categories a figure comes from. */
@Component({
  selector: 'app-breakdown-panel',
  imports: [
    EmptyState,
    FullNumberPipe,
    Panel,
    PercentPipe,
    PluralPipe,
    SelectMenu,
    Tabs,
    TranslocoPipe,
  ],
  templateUrl: './breakdown-panel.html',
  styleUrl: './breakdown-panel.scss',
})
export class BreakdownPanel {
  private readonly translator = inject(Translator);
  protected readonly icon = mdiChartBar;

  readonly breakdowns = input.required<readonly Breakdown[]>();

  protected readonly dimension = signal<BreakdownDimension>('mod');
  protected readonly measure = signal<BreakdownMeasure>('downloadsGained');
  protected readonly dimensions = computed<TabOption<BreakdownDimension>[]>(() =>
    DIMENSIONS.map((value) => ({
      value,
      label: this.translator.translate(`analytics.breakdown.${value}`),
    })),
  );
  protected readonly measures = computed<SelectOption<BreakdownMeasure>[]>(() =>
    MEASURES.map((value) => ({
      value,
      label: this.translator.translate(`analytics.mods.${value}`),
    })),
  );
  protected readonly current = computed(() =>
    this.breakdowns().find(
      (item) => item.dimension === this.dimension() && item.measure === this.measure(),
    ),
  );
  /** Bars are drawn against the longest one. */
  protected readonly longest = computed(() => {
    const { slices = [], others } = this.current() ?? {};
    return Math.max(...slices.map((slice) => slice.share), others?.share ?? 0);
  });
}
