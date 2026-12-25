import { Component, computed, inject, input, output, signal, viewChild } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiArrowDown, mdiArrowUp, mdiSort } from '@mdi/js';

import { DecimalPipe, FullNumberPipe, PercentPipe } from '../../../core/format/format.pipes';
import { Formatter } from '../../../core/format/formatter';
import { PluralPipe } from '../../../core/i18n/plural.pipe';
import { Translator } from '../../../core/i18n/translator';
import type { ModAnalytics } from '../../../core/ipc/bindings/ModAnalytics';
import type { UnknownReason } from '../../../core/ipc/bindings/UnknownReason';
import { Button } from '../../../shared/button/button';
import { Delta } from '../../../shared/delta/delta';
import { Icon } from '../../../shared/icon/icon';
import { ModThumbnail } from '../../../shared/mod-thumbnail/mod-thumbnail';
import { Panel } from '../../../shared/panel/panel';
import { SelectMenu, type SelectOption } from '../../../shared/select-menu/select-menu';
import { UnknownValue } from '../../../shared/unknown-value/unknown-value';
import { gapKey } from '../unknown-reason';
import {
  COLUMNS,
  type ComparisonColumn,
  type ComparisonSort,
  sortRows,
} from './comparison-columns';

const SHOWN_AT_FIRST = 10;

/** One line per mod. A narrow table keeps the column it is sorted by. */
@Component({
  selector: 'app-mods-comparison',
  imports: [
    Button,
    DecimalPipe,
    Delta,
    FullNumberPipe,
    Icon,
    ModThumbnail,
    Panel,
    PercentPipe,
    PluralPipe,
    SelectMenu,
    TranslocoPipe,
    UnknownValue,
  ],
  templateUrl: './mods-comparison.html',
  styleUrl: './mods-comparison.scss',
})
export class ModsComparison {
  private readonly formatter = inject(Formatter);
  private readonly translator = inject(Translator);
  private readonly panel = viewChild.required(Panel);
  protected readonly columns = COLUMNS;
  protected readonly icons = { descending: mdiArrowDown, ascending: mdiArrowUp, sort: mdiSort };

  readonly mods = input.required<readonly ModAnalytics[]>();
  /** Set when no mod is known before that day: not worth repeating on every line. */
  readonly followedFrom = input.required<string | null>();
  /** Uid of the mod to analyse on its own. */
  readonly chosen = output<string>();

  protected readonly sort = signal<ComparisonSort>('downloadsGained');
  protected readonly expanded = signal(false);
  private readonly sorted = computed(() => sortRows(this.mods(), this.sort()));
  protected readonly shown = computed(() =>
    this.expanded() ? this.sorted() : this.sorted().slice(0, SHOWN_AT_FIRST),
  );
  protected readonly hiddenCount = computed(() => this.mods().length - this.shown().length);
  protected readonly sortOptions = computed<SelectOption<ComparisonSort>[]>(() => [
    ...COLUMNS.map(({ key, label }) => ({ value: key, label: this.translator.translate(label) })),
    { value: 'name', label: this.translator.translate('mods.sort.name') },
  ]);

  /** Which days the gain covers when they are not those of the period. */
  protected sinceOf({ downloadsSince, knownFrom }: ModAnalytics): string {
    if (downloadsSince !== null) {
      const date = this.formatter.shortDate(downloadsSince);
      return this.translator.translate('analytics.mods.countedSince', { date });
    }
    if (knownFrom !== null && knownFrom !== this.followedFrom()) {
      const date = this.formatter.shortDate(knownFrom);
      return this.translator.translate('analytics.mods.knownSince', { date });
    }
    return '';
  }

  protected whyUnknown(column: ComparisonColumn): string {
    const reasons: Partial<Record<ComparisonColumn, UnknownReason>> = {
      endorsementsGained: 'notCovered',
      endorsementRate: 'tooFew',
    };
    return this.translator.translate(gapKey(reasons[column] ?? 'notObserved'));
  }

  protected expand(): void {
    this.expanded.set(true);
    this.panel().focusHeading();
  }
}
