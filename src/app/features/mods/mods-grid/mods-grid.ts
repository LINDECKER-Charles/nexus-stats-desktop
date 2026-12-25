import { Component, input } from '@angular/core';

import type { ModOverview } from '../../../core/ipc/bindings/ModOverview';
import { ModCard } from '../../../shared/mod-card/mod-card';

@Component({
  selector: 'app-mods-grid',
  imports: [ModCard],
  template: `
    <ul class="grid">
      @for (mod of mods(); track mod.uid) {
        <li class="cell"><app-mod-card [mod]="mod" /></li>
      }
    </ul>
  `,
  styleUrl: './mods-grid.scss',
})
export class ModsGrid {
  readonly mods = input.required<readonly ModOverview[]>();
}
