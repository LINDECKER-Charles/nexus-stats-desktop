import { Component, inject } from '@angular/core';
import { RouterLink } from '@angular/router';
import { IonRouterLinkWithHref, type ViewWillEnter } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiForum, mdiMagnify, mdiPlayBoxMultiple } from '@mdi/js';

import { ModsStore } from '../../core/state/mods.store';
import { POSTS_SHOWN } from '../../core/state/posts-shown';
import { Button } from '../../shared/button/button';
import { EmptyState } from '../../shared/empty-state/empty-state';
import { ErrorState } from '../../shared/error-state/error-state';
import { Icon } from '../../shared/icon/icon';
import { NoMods } from '../../shared/no-mods/no-mods';
import { Page } from '../../shared/page/page';
import { Panel } from '../../shared/panel/panel';
import { ModsGrid } from './mods-grid/mods-grid';
import { ModsGridSkeleton } from './mods-grid/mods-grid-skeleton';
import { ModsTable } from './mods-table/mods-table';
import { ModsToolbar } from './mods-toolbar/mods-toolbar';
import { ModsViewPreference } from './mods-view';

@Component({
  selector: 'app-mods-page',
  imports: [
    Button,
    EmptyState,
    ErrorState,
    Icon,
    IonRouterLinkWithHref,
    ModsGrid,
    ModsGridSkeleton,
    ModsTable,
    ModsToolbar,
    NoMods,
    Page,
    Panel,
    RouterLink,
    TranslocoPipe,
  ],
  templateUrl: './mods.page.html',
  styleUrl: './mods.page.scss',
})
export class ModsPage implements ViewWillEnter {
  protected readonly mods = inject(ModsStore);
  protected readonly postsShown = inject(POSTS_SHOWN);
  protected readonly preference = inject(ModsViewPreference);
  protected readonly icons = { posts: mdiForum, search: mdiMagnify, videos: mdiPlayBoxMultiple };

  ionViewWillEnter(): void {
    void this.mods.load();
  }

  protected resetFilters(): void {
    this.mods.updateQuery({ search: '', game: null });
  }
}
