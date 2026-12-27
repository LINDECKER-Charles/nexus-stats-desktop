import {
  afterNextRender,
  Component,
  ElementRef,
  inject,
  Injector,
  input,
  model,
  signal,
  viewChild,
} from '@angular/core';
import { mdiMenuDown, mdiPuzzle } from '@mdi/js';

import type { ModRef } from '../../../core/ipc/bindings/ModRef';
import { Button } from '../../../shared/button/button';
import { Dropdown } from '../../../shared/dropdown/dropdown';
import { Icon } from '../../../shared/icon/icon';
import { ModsChecklist } from '../../../shared/mods-checklist/mods-checklist';

let nextId = 0;

/** Button opening the mods to tick. Every tick applies at once. */
@Component({
  selector: 'app-mods-menu',
  imports: [Button, Dropdown, Icon, ModsChecklist],
  template: `
    <button
      #trigger
      type="button"
      appButton="secondary"
      size="sm"
      [disabled]="disabled()"
      [attr.popovertarget]="panelId"
      [attr.aria-expanded]="menu.isOpen()"
      [attr.aria-label]="label()"
    >
      <app-icon [path]="icons.mods" />
      {{ text() }}
      <app-icon [path]="icons.open" />
    </button>
    <div
      #menu="appDropdown"
      #panel
      role="dialog"
      [appDropdown]="trigger"
      [id]="panelId"
      [attr.aria-label]="label()"
      (beforetoggle)="onToggle($event)"
    >
      <!-- There may be dozens of lines: only the list that is open is drawn. -->
      <div class="list">
        @if (menu.isOpen()) {
          <app-mods-checklist [mods]="mods()" [pinned]="pinned()" [(selected)]="selected" />
        }
      </div>
    </div>
  `,
  styles: `
    :host {
      display: inline-flex;
    }

    /* The panel is placed before the list is drawn. */
    .list {
      width: 280px;
      max-width: calc(100vw - 32px);
      height: 336px;
    }
  `,
})
export class ModsMenu {
  private readonly injector = inject(Injector);
  private readonly panel = viewChild.required<unknown, ElementRef<HTMLElement>>('panel', {
    read: ElementRef,
  });
  protected readonly icons = { mods: mdiPuzzle, open: mdiMenuDown };
  protected readonly panelId = `nsd-mods-menu-${nextId++}`;

  readonly text = input.required<string>();
  /** Says what the mods are for: the same button is on every line. */
  readonly label = input.required<string>();
  readonly mods = input.required<readonly ModRef[]>();
  readonly selected = model.required<ReadonlySet<string>>();
  readonly disabled = input(false);
  /** Those ticked when the list opened: a line must not move when it is clicked. */
  protected readonly pinned = signal<ReadonlySet<string>>(new Set());

  protected onToggle(event: ToggleEvent): void {
    if (event.newState !== 'open') {
      return;
    }
    this.pinned.set(this.selected());
    afterNextRender(
      { read: () => this.panel().nativeElement.querySelector('input')?.focus() },
      { injector: this.injector },
    );
  }
}
