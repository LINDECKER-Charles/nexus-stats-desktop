import { Component, computed, inject, input, linkedSignal, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { Clock } from '../../../core/format/clock';
import { Translator } from '../../../core/i18n/translator';
import type { AnalyticsPeriod } from '../../../core/ipc/bindings/AnalyticsPeriod';
import type { DayRange } from '../../../core/ipc/bindings/DayRange';
import { type TabOption, Tabs } from '../../../shared/tabs/tabs';
import {
  choiceOf,
  FIRST_DAY,
  PERIOD_CHOICES,
  type PeriodChoice,
  periodOf,
  rangeProblem,
} from './period-choice';

/** Ready-made periods, or two dates. */
@Component({
  selector: 'app-period-filter',
  imports: [Tabs, TranslocoPipe],
  template: `
    <app-tabs
      appearance="segmented"
      [label]="'analytics.period.label' | transloco"
      [options]="options()"
      [value]="choice()"
      (valueChange)="choose($event)"
    />
    @if (choice() === 'custom') {
      <div class="dates">
        @for (end of ends; track end) {
          <label class="date">
            <span class="nsd-body-sm">{{ 'analytics.period.' + end | transloco }}</span>
            <input
              #field
              type="date"
              class="nsd-field"
              required
              [min]="firstDay"
              [max]="clock.today()"
              [value]="asked()[end]"
              [attr.aria-invalid]="problem() === end || problem() === 'order'"
              [attr.aria-describedby]="problem() ? errorId : null"
              (change)="setDate(end, field.value)"
            />
          </label>
        }
      </div>
      @if (problem(); as key) {
        <p class="nsd-field-error" role="alert" [id]="errorId">
          {{ 'analytics.period.invalid.' + key | transloco }}
        </p>
      }
    }
  `,
  styleUrl: './period-filter.scss',
})
export class PeriodFilter {
  private readonly translator = inject(Translator);
  protected readonly clock = inject(Clock);
  protected readonly ends = ['first', 'last'] as const;
  protected readonly firstDay = FIRST_DAY;
  protected readonly errorId = 'analytics-period-error';

  readonly period = input.required<AnalyticsPeriod>();
  /** The days on screen. */
  readonly range = input.required<DayRange>();
  readonly periodChange = output<AnalyticsPeriod>();

  protected readonly choice = computed(() => choiceOf(this.period()));
  protected readonly options = computed<TabOption<PeriodChoice>[]>(() =>
    PERIOD_CHOICES.map((value) => ({
      value,
      label: this.translator.translate(`analytics.period.${value}`),
    })),
  );
  /**
   * What the fields start from. They must not be given what they hold back: a date missing its day
   * reads as empty, and writing that would clear its month and its year.
   */
  protected readonly asked = computed<DayRange>(() => {
    const period = this.period();
    return period.type === 'custom' ? { first: period.first, last: period.last } : this.range();
  });
  /** What the fields hold, which is only asked for once it makes a period. */
  private readonly draft = linkedSignal<DayRange>(() => this.asked());
  protected readonly problem = computed(() => rangeProblem(this.draft(), this.clock.today()));

  protected choose(choice: PeriodChoice): void {
    if (choice !== this.choice()) {
      this.periodChange.emit(periodOf(choice, this.range()));
    }
  }

  protected setDate(end: keyof DayRange, day: string): void {
    this.draft.update((draft) => ({ ...draft, [end]: day }));
    if (this.problem() === null) {
      this.periodChange.emit({ type: 'custom', ...this.draft() });
    }
  }
}
