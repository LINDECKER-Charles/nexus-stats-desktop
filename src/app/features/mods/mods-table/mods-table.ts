import { Component, inject, input, output } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiArrowDown, mdiArrowUp, mdiDownload, mdiForum, mdiThumbUp } from '@mdi/js';

import { FullNumberPipe } from '../../../core/format/format.pipes';
import type { TranslationKey } from '../../../core/i18n/translation-key';
import type { Metric } from '../../../core/ipc/bindings/Metric';
import type { ModOverview } from '../../../core/ipc/bindings/ModOverview';
import type { ModSort } from '../../../core/state/mod-sorting';
import { POSTS_SHOWN } from '../../../core/state/posts-shown';
import { Delta } from '../../../shared/delta/delta';
import { Icon } from '../../../shared/icon/icon';
import { ModThumbnail } from '../../../shared/mod-thumbnail/mod-thumbnail';
import { RelativeTime } from '../../../shared/relative-time/relative-time';
import { UnknownValue } from '../../../shared/unknown-value/unknown-value';

interface NumberColumn {
  readonly sort: Exclude<ModSort, 'name' | 'updatedAt' | 'posts'>;
  readonly label: TranslationKey;
  readonly metric: Metric;
  readonly kind: 'gain' | 'total';
  /** The higher, the sooner the column goes when the table gets narrow. */
  readonly priority: 1 | 2 | 3;
}

const NUMBER_COLUMNS: readonly NumberColumn[] = [
  { sort: 'downloadsToday', label: 'mods.today', metric: 'downloads', kind: 'gain', priority: 1 },
  {
    sort: 'downloadsLast7Days',
    label: 'mods.sevenDays',
    metric: 'downloads',
    kind: 'gain',
    priority: 3,
  },
  { sort: 'downloads', label: 'mods.total', metric: 'downloads', kind: 'total', priority: 1 },
  {
    sort: 'endorsementsToday',
    label: 'mods.today',
    metric: 'endorsements',
    kind: 'gain',
    priority: 2,
  },
  {
    sort: 'endorsementsLast7Days',
    label: 'mods.sevenDays',
    metric: 'endorsements',
    kind: 'gain',
    priority: 3,
  },
  { sort: 'endorsements', label: 'mods.total', metric: 'endorsements', kind: 'total', priority: 2 },
];

/** Every mod on one line, sortable from the column headers. */
@Component({
  selector: 'app-mods-table',
  imports: [
    Delta,
    FullNumberPipe,
    Icon,
    ModThumbnail,
    RelativeTime,
    RouterLink,
    TranslocoPipe,
    UnknownValue,
  ],
  templateUrl: './mods-table.html',
  styleUrl: './mods-table.scss',
})
export class ModsTable {
  protected readonly columns = NUMBER_COLUMNS;
  protected readonly postsShown = inject(POSTS_SHOWN);
  protected readonly icons = {
    descending: mdiArrowDown,
    ascending: mdiArrowUp,
    downloads: mdiDownload,
    endorsements: mdiThumbUp,
    posts: mdiForum,
  };

  readonly mods = input.required<readonly ModOverview[]>();
  readonly sort = input.required<ModSort>();
  readonly sortChange = output<ModSort>();

  /** Direction is fixed by the kind of data: names from A to Z, the rest from the highest. */
  protected ariaSort(column: ModSort): 'ascending' | 'descending' | null {
    if (column !== this.sort()) {
      return null;
    }
    return column === 'name' ? 'ascending' : 'descending';
  }
}
