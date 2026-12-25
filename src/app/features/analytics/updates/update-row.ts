import { Component, computed, inject, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { LongDatePipe } from '../../../core/format/format.pipes';
import { Formatter } from '../../../core/format/formatter';
import { PluralPipe } from '../../../core/i18n/plural.pipe';
import type { Metric } from '../../../core/ipc/bindings/Metric';
import type { UpdateEffect } from '../../../core/ipc/bindings/UpdateEffect';
import { ModThumbnail } from '../../../shared/mod-thumbnail/mod-thumbnail';
import { FigureChange } from '../figure-change';

/** One update: which one, and the average per day on both sides of it. */
@Component({
  selector: 'app-update-row',
  imports: [FigureChange, LongDatePipe, ModThumbnail, PluralPipe, TranslocoPipe],
  template: `
    <div class="mod">
      <app-mod-thumbnail class="mod__picture" [mod]="update().mod" />
      <div class="mod__names">
        <span class="mod__name">{{ update().mod.name }}</span>
        <span class="details">
          @if (update().version; as version) {
            {{ 'mods.version' | transloco: { version } }} ·
          }
          {{ update().day | longDate }}
          @if (update().days > 0) {
            · {{ update().days | plural: 'analytics.updates.days' }}
          }
        </span>
        @if (update().overlapping) {
          <span class="details">{{ 'analytics.updates.overlapping' | transloco }}</span>
        }
      </div>
    </div>
    @for (side of sides(); track side.metric) {
      <div class="figure">
        <span class="figure__label">{{ 'analytics.updates.' + side.metric | transloco }}</span>
        @if (side.value !== null) {
          <span class="figure__value">{{ side.value }}</span>
        }
        <app-figure-change unit="average" [figure]="side.figure" />
      </div>
    }
  `,
  styleUrl: './update-row.scss',
})
export class UpdateRow {
  private readonly formatter = inject(Formatter);

  readonly update = input.required<UpdateEffect>();

  protected readonly sides = computed(() =>
    (['downloads', 'endorsements'] as const satisfies Metric[]).map((metric) => {
      const figure = this.update()[metric];
      const value = figure.value === null ? null : this.formatter.decimal(figure.value);
      return { metric, figure, value };
    }),
  );
}
