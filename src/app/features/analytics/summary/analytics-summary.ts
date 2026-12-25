import { Component, computed, inject, input } from '@angular/core';
import {
  mdiCalendarStar,
  mdiChartTimelineVariant,
  mdiDownload,
  mdiPercentOutline,
  mdiThumbUp,
} from '@mdi/js';

import { Formatter } from '../../../core/format/formatter';
import type { TranslationKey } from '../../../core/i18n/translation-key';
import { Translator } from '../../../core/i18n/translator';
import type { AnalyticsSummary } from '../../../core/ipc/bindings/AnalyticsSummary';
import type { DayRange } from '../../../core/ipc/bindings/DayRange';
import type { Figure } from '../../../core/ipc/bindings/Figure';
import { StatTile } from '../../../shared/stat-tile/stat-tile';
import { FigureChange, type FigureUnit, formatFigure } from '../figure-change';

interface Tile {
  readonly label: TranslationKey;
  readonly icon: string;
  readonly figure: Figure;
  readonly unit: FigureUnit;
  readonly text: string;
  readonly detail: string;
}

/** Headline figures of the period, each compared with the period before. */
@Component({
  selector: 'app-analytics-summary',
  imports: [FigureChange, StatTile],
  template: `
    @for (tile of tiles(); track tile.label) {
      <app-stat-tile
        size="lg"
        [label]="translate(tile.label)"
        [icon]="tile.icon"
        [value]="tile.figure.value"
        [text]="tile.text"
        [unknown]="translate('common.unknown')"
      >
        @if (tile.detail) {
          <span class="detail">{{ tile.detail }}</span>
        }
        <app-figure-change [figure]="tile.figure" [unit]="tile.unit" />
      </app-stat-tile>
    }
  `,
  styleUrl: './analytics-summary.scss',
})
export class AnalyticsSummaryTiles {
  private readonly formatter = inject(Formatter);
  private readonly translator = inject(Translator);

  readonly summary = input.required<AnalyticsSummary>();
  /** The days on screen. */
  readonly range = input.required<DayRange>();

  protected readonly tiles = computed<Tile[]>(() => {
    const summary = this.summary();
    const { bestDayOn } = summary;
    return [
      this.tile('metrics.downloads', mdiDownload, summary.downloads, 'count'),
      this.tile('metrics.endorsements', mdiThumbUp, summary.endorsements, 'count'),
      this.tile(
        'analytics.summary.endorsementRate',
        mdiPercentOutline,
        summary.endorsementRate,
        'percent',
        this.rateDays(summary.endorsementRateRange),
      ),
      this.tile(
        'analytics.summary.downloadsPerDay',
        mdiChartTimelineVariant,
        summary.downloadsPerDay,
        'average',
        this.averageDays(summary),
      ),
      this.tile(
        'analytics.summary.bestDay',
        mdiCalendarStar,
        summary.bestDay,
        'count',
        bestDayOn ? this.formatter.longDate(bestDayOn) : '',
      ),
    ];
  });

  protected translate(key: TranslationKey): string {
    return this.translator.translate(key);
  }

  /** Told when they are not the days of the other figures. */
  private rateDays(days: DayRange | null): string {
    const { first, last } = this.range();
    return days === null || (days.first === first && days.last === last)
      ? ''
      : this.translator.translate('analytics.range', {
          first: this.formatter.shortDate(days.first),
          last: this.formatter.shortDate(days.last),
        });
  }

  private averageDays({ measuredDays, measuredSince }: AnalyticsSummary): string {
    const days = this.translator.plural('analytics.summary.measuredDays', measuredDays);
    if (measuredSince === null) {
      return days;
    }
    const date = this.formatter.shortDate(measuredSince);
    return `${days}. ${this.translator.translate('analytics.summary.measuredSince', { date })}`;
  }

  private tile(
    label: TranslationKey,
    icon: string,
    figure: Figure,
    unit: FigureUnit,
    detail = '',
  ): Tile {
    const { value } = figure;
    return {
      label,
      icon,
      figure,
      unit,
      text: value === null ? '' : formatFigure(value, unit, this.formatter),
      detail: value === null ? '' : detail,
    };
  }
}
