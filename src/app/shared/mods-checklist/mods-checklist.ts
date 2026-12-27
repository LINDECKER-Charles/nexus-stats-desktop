import { Component, computed, input, model, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import type { ModRef } from '../../core/ipc/bindings/ModRef';
import { searchMods } from '../../core/state/mod-sorting';

/** Ticks several mods, found by name. */
@Component({
  selector: 'app-mods-checklist',
  imports: [TranslocoPipe],
  template: `
    <div class="search">
      <input
        #field
        type="search"
        class="nsd-field"
        autocomplete="off"
        spellcheck="false"
        [attr.aria-label]="'mods.searchPlaceholder' | transloco"
        [placeholder]="'mods.searchPlaceholder' | transloco"
        [value]="search()"
        (input)="search.set(field.value)"
        (keydown.enter)="$event.preventDefault()"
      />
    </div>
    <ul class="list">
      @for (mod of matches(); track mod.uid) {
        <li>
          <label class="nsd-dropdown__item">
            <input
              type="checkbox"
              class="check"
              [checked]="selected().has(mod.uid)"
              (change)="toggle(mod.uid)"
            />
            <span class="names">
              <span>{{ mod.name }}</span>
              <span class="names__game">{{ mod.gameName }}</span>
            </span>
          </label>
        </li>
      } @empty {
        <li class="none">{{ 'empty.search.title' | transloco }}</li>
      }
    </ul>
  `,
  styleUrl: './mods-checklist.scss',
})
export class ModsChecklist {
  readonly mods = input.required<readonly ModRef[]>();
  /** Uids of the mods ticked. */
  readonly selected = model.required<ReadonlySet<string>>();
  /** Uids to list first. Not simply those ticked: a line must not move when it is clicked. */
  readonly pinned = input<ReadonlySet<string>>(new Set());

  protected readonly search = signal('');
  protected readonly matches = computed(() => {
    const found = searchMods(this.mods(), this.search());
    const pinned = this.pinned();
    return [
      ...found.filter((mod) => pinned.has(mod.uid)),
      ...found.filter((mod) => !pinned.has(mod.uid)),
    ];
  });

  clearSearch(): void {
    this.search.set('');
  }

  protected toggle(uid: string): void {
    const next = new Set(this.selected());
    if (!next.delete(uid)) {
      next.add(uid);
    }
    this.selected.set(next);
  }
}
