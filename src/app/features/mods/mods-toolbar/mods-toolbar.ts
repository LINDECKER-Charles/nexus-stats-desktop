import { Component, computed, inject, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiFilterVariant, mdiSort } from '@mdi/js';

import { PluralPipe } from '../../../core/i18n/plural.pipe';
import { Translator } from '../../../core/i18n/translator';
import { MOD_SORTS, type ModQuery, type ModSort } from '../../../core/state/mod-sorting';
import { POSTS_SHOWN } from '../../../core/state/posts-shown';
import { SearchField } from '../../../shared/search-field/search-field';
import { SelectMenu, type SelectOption } from '../../../shared/select-menu/select-menu';
import { type TabOption, Tabs } from '../../../shared/tabs/tabs';
import type { ModsView } from '../mods-view';

/** Search, filter, sort and display of the list of mods. */
@Component({
  selector: 'app-mods-toolbar',
  imports: [PluralPipe, SearchField, SelectMenu, Tabs, TranslocoPipe],
  templateUrl: './mods-toolbar.html',
  styleUrl: './mods-toolbar.scss',
})
export class ModsToolbar {
  private readonly translator = inject(Translator);
  private readonly postsShown = inject(POSTS_SHOWN);
  protected readonly icons = { filter: mdiFilterVariant, sort: mdiSort };

  readonly query = input.required<ModQuery>();
  readonly games = input.required<readonly string[]>();
  readonly resultCount = input.required<number>();
  readonly view = input.required<ModsView>();
  readonly queryChange = output<Partial<ModQuery>>();
  readonly viewChange = output<ModsView>();

  protected readonly gameOptions = computed<SelectOption<string | null>[]>(() => [
    { value: null, label: this.translator.translate('mods.allGames') },
    ...this.games().map((game) => ({ value: game, label: game })),
  ]);
  protected readonly sortOptions = computed<SelectOption<ModSort>[]>(() =>
    MOD_SORTS.filter((sort) => sort !== 'posts' || this.postsShown).map((sort) => ({
      value: sort,
      label: this.translator.translate(`mods.sort.${sort}`),
    })),
  );
  protected readonly viewOptions = computed<TabOption<ModsView>[]>(() => [
    { value: 'grid', label: this.translator.translate('mods.grid') },
    { value: 'table', label: this.translator.translate('mods.table') },
  ]);
}
