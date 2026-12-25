import {
  afterNextRender,
  Component,
  computed,
  ElementRef,
  inject,
  Injector,
  input,
  linkedSignal,
  model,
  signal,
  viewChild,
} from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import type { ModRef } from '../../core/ipc/bindings/ModRef';
import { queryMods } from '../../core/state/mod-sorting';
import { ModsStore } from '../../core/state/mods.store';
import { Button } from '../../shared/button/button';
import { ErrorState } from '../../shared/error-state/error-state';
import { ModThumbnail } from '../../shared/mod-thumbnail/mod-thumbnail';
import { SearchField } from '../../shared/search-field/search-field';
import { nextIndex } from '../../shared/select-menu/list-navigation';
import { Skeleton } from '../../shared/skeleton/skeleton';

let nextId = 0;

/** Searches one mod of the account, then shows the one chosen. */
@Component({
  selector: 'app-mod-picker',
  imports: [Button, ErrorState, ModThumbnail, SearchField, Skeleton, TranslocoPipe],
  templateUrl: './mod-picker.html',
  styleUrl: './mod-picker.scss',
})
export class ModPicker {
  private readonly injector = inject(Injector);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  private readonly list = viewChild<ElementRef<HTMLElement>>('list');
  private readonly change = viewChild<ElementRef<HTMLElement>>('change');
  protected readonly mods = inject(ModsStore);
  private readonly id = `nsd-mod-picker-${nextId++}`;
  protected readonly labelId = `${this.id}-label`;

  readonly uid = model.required<string | null>();
  /** Used when the mod is not in the list any more. */
  readonly known = input<ModRef | null>(null);
  readonly invalid = input(false);
  readonly errorId = input('');

  protected readonly search = signal('');
  protected readonly matches = computed(() =>
    queryMods(this.mods.data() ?? [], { search: this.search(), game: null, sort: 'name' }),
  );
  protected readonly active = linkedSignal({ source: this.matches, computation: () => 0 });
  protected readonly selected = computed<ModRef | null>(() => {
    const uid = this.uid();
    const known = this.known();
    return this.mods.data()?.find((mod) => mod.uid === uid) ?? (known?.uid === uid ? known : null);
  });

  focus(): void {
    this.host.querySelector<HTMLElement>('input, button, [tabindex]')?.focus();
  }

  protected optionId(index: number): string {
    return `${this.id}-${index}`;
  }

  protected choose(uid: string): void {
    this.uid.set(uid);
    this.search.set('');
    this.afterRender(() => this.change()?.nativeElement.focus());
  }

  protected reopen(): void {
    this.uid.set(null);
    this.afterRender(() => this.focus());
  }

  protected enterList(event: Event): void {
    event.preventDefault();
    this.list()?.nativeElement.focus();
  }

  /** Enter would submit the form around: here it picks the mod when only one is left. */
  protected chooseOnly(event: Event): void {
    event.preventDefault();
    const [first, second] = this.matches();
    if (first && !second) {
      this.choose(first.uid);
    }
  }

  protected onKeydown(event: KeyboardEvent): void {
    const target = this.matches()[this.active()];
    if (target && (event.key === 'Enter' || event.key === ' ')) {
      event.preventDefault();
      this.choose(target.uid);
      return;
    }
    const labels = this.matches().map((mod) => mod.name);
    const index =
      event.ctrlKey || event.metaKey || event.altKey
        ? null
        : nextIndex(event.key, this.active(), labels);
    if (index !== null) {
      event.preventDefault();
      this.active.set(index);
      this.list()?.nativeElement.children[index]?.scrollIntoView({ block: 'nearest' });
    }
  }

  private afterRender(run: () => void): void {
    afterNextRender({ read: run }, { injector: this.injector });
  }
}
