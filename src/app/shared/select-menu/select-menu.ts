import {
  booleanAttribute,
  Component,
  computed,
  ElementRef,
  input,
  model,
  signal,
  viewChild,
} from '@angular/core';
import { mdiCheck, mdiMenuDown, mdiUnfoldMoreHorizontal } from '@mdi/js';

import { Dropdown } from '../dropdown/dropdown';
import { Icon } from '../icon/icon';
import { nextIndex } from './list-navigation';

export interface SelectOption<T> {
  readonly value: T;
  readonly label: string;
}

let nextId = 0;

/** Select-only combobox: focus stays on the button, the list is driven from the keyboard. */
@Component({
  selector: 'app-select-menu',
  imports: [Dropdown, Icon],
  templateUrl: './select-menu.html',
  styleUrl: './select-menu.scss',
})
export class SelectMenu<T> {
  protected readonly icons = {
    check: mdiCheck,
    field: mdiMenuDown,
    toolbar: mdiUnfoldMoreHorizontal,
  };
  protected readonly listId = `nsd-select-${nextId++}`;
  protected readonly activeIndex = signal(-1);
  private readonly dropdown = viewChild.required(Dropdown);
  private readonly list = viewChild.required<unknown, ElementRef<HTMLElement>>('list', {
    read: ElementRef,
  });

  readonly options = input.required<readonly SelectOption<T>[]>();
  readonly value = model.required<T>();
  /** Accessible name. */
  readonly label = input.required<string>();
  /** `toolbar` is the 28 px sort and filter control, `field` the 36 px form control. */
  readonly appearance = input<'toolbar' | 'field'>('toolbar');
  readonly icon = input<string | null>(null);
  readonly disabled = input(false, { transform: booleanAttribute });

  protected readonly selectedIndex = computed(() =>
    this.options().findIndex((option) => Object.is(option.value, this.value())),
  );
  protected readonly selectedLabel = computed(
    () => this.options()[this.selectedIndex()]?.label ?? '',
  );

  protected onToggle(event: ToggleEvent): void {
    this.activeIndex.set(event.newState === 'open' ? this.selectedIndex() : -1);
  }

  protected onKeydown(event: KeyboardEvent, trigger: HTMLElement): void {
    const open = this.dropdown().isOpen();
    if (open && (event.key === 'Enter' || event.key === ' ')) {
      event.preventDefault();
      this.selectAt(this.activeIndex());
      return;
    }
    if (open && event.key === 'Tab') {
      this.dropdown().close();
      return;
    }
    const target = nextIndex(
      event.key,
      open ? this.activeIndex() : this.selectedIndex() - 1,
      this.options().map((option) => option.label),
    );
    if (target === null || event.ctrlKey || event.metaKey || event.altKey) {
      return;
    }
    event.preventDefault();
    if (!open) {
      trigger.click();
    }
    this.activeIndex.set(target);
    this.optionElement(target)?.scrollIntoView({ block: 'nearest' });
  }

  protected selectAt(index: number): void {
    const option = this.options()[index];
    if (option) {
      this.value.set(option.value);
    }
    this.dropdown().close();
  }

  private optionElement(index: number): Element | undefined {
    return this.list().nativeElement.children[index];
  }
}
