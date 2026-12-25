import { Component, computed, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiPuzzle } from '@mdi/js';

import { SyncStore } from '../../core/state/sync.store';
import { EmptyState } from '../empty-state/empty-state';
import { Panel } from '../panel/panel';

/** Tells an account without any public mod from one whose mods were never read. */
@Component({
  selector: 'app-no-mods',
  imports: [EmptyState, Panel, TranslocoPipe],
  template: `
    <app-panel>
      <app-empty-state
        [icon]="icon"
        [heading]="'empty.' + reason() + '.title' | transloco"
        [message]="'empty.' + reason() + '.message' | transloco"
      />
    </app-panel>
  `,
})
export class NoMods {
  private readonly sync = inject(SyncStore);
  protected readonly icon = mdiPuzzle;
  protected readonly reason = computed(() =>
    this.sync.lastSuccessAt() === null ? 'firstSync' : 'mods',
  );
}
