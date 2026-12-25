import { Component, computed, inject, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiFilterVariant } from '@mdi/js';

import { Translator } from '../../../core/i18n/translator';
import type { AnalyticsQuery } from '../../../core/ipc/bindings/AnalyticsQuery';
import type { AnalyticsScope } from '../../../core/ipc/bindings/AnalyticsScope';
import type { DayRange } from '../../../core/ipc/bindings/DayRange';
import { ModsStore } from '../../../core/state/mods.store';
import { SelectMenu, type SelectOption } from '../../../shared/select-menu/select-menu';
import { ModsFilter } from './mods-filter';
import { PeriodFilter } from './period-filter';

/** Period and mods that the whole screen follows. Choosing mods replaces the game, and conversely. */
@Component({
  selector: 'app-analytics-filters',
  imports: [ModsFilter, PeriodFilter, SelectMenu, TranslocoPipe],
  template: `
    <app-period-filter
      [period]="query().period"
      [range]="range()"
      (periodChange)="queryChange.emit({ period: $event })"
    />
    <div class="scope">
      @if (mods.games().length > 1) {
        <app-select-menu
          [label]="'mods.game' | transloco"
          [icon]="icon"
          [options]="games()"
          [value]="game()"
          (valueChange)="chooseGame($event)"
        />
      }
      <app-mods-filter [uids]="uids()" (uidsChange)="chooseMods($event)" />
    </div>
  `,
  styles: `
    :host,
    .scope {
      display: flex;
      flex-wrap: wrap;
      align-items: flex-start;
      gap: 8px;
      min-width: 0;
    }

    :host {
      justify-content: space-between;
    }
  `,
})
export class AnalyticsFilters {
  private readonly translator = inject(Translator);
  protected readonly mods = inject(ModsStore);
  protected readonly icon = mdiFilterVariant;

  readonly query = input.required<AnalyticsQuery>();
  /** The days on screen. */
  readonly range = input.required<DayRange>();
  readonly queryChange = output<Partial<AnalyticsQuery>>();

  protected readonly game = computed(() => {
    const { scope } = this.query();
    return scope.type === 'game' ? scope.name : null;
  });
  protected readonly uids = computed(() => {
    const { scope } = this.query();
    return scope.type === 'mods' ? scope.uids : [];
  });
  protected readonly games = computed<SelectOption<string | null>[]>(() => [
    { value: null, label: this.translator.translate('mods.allGames') },
    ...this.mods.games().map((game) => ({ value: game, label: game })),
  ]);

  protected chooseGame(name: string | null): void {
    if (name !== this.game()) {
      this.changeScope(name === null ? { type: 'all' } : { type: 'game', name });
    }
  }

  protected chooseMods(uids: string[]): void {
    this.changeScope(uids.length === 0 ? { type: 'all' } : { type: 'mods', uids });
  }

  private changeScope(scope: AnalyticsScope): void {
    this.queryChange.emit({ scope });
  }
}
