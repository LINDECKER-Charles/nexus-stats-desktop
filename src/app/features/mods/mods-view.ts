import { DOCUMENT, inject, Injectable, signal } from '@angular/core';

export type ModsView = 'grid' | 'table';

const STORAGE_KEY = 'nsd.mods-view';

/** Remembers how the user likes the list of mods. */
@Injectable({ providedIn: 'root' })
export class ModsViewPreference {
  private readonly storage = inject(DOCUMENT).defaultView?.localStorage;
  private readonly current = signal<ModsView>(
    this.storage?.getItem(STORAGE_KEY) === 'table' ? 'table' : 'grid',
  );

  readonly view = this.current.asReadonly();

  set(view: ModsView): void {
    this.current.set(view);
    this.storage?.setItem(STORAGE_KEY, view);
  }
}
