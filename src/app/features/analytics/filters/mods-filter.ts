import { Component, computed, inject, input, output, signal, viewChild } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiMenuDown, mdiPuzzle } from '@mdi/js';

import { PluralPipe } from '../../../core/i18n/plural.pipe';
import { AnalyticsStore } from '../../../core/state/analytics.store';
import { ModsStore } from '../../../core/state/mods.store';
import { Button } from '../../../shared/button/button';
import { Dropdown } from '../../../shared/dropdown/dropdown';
import { Icon } from '../../../shared/icon/icon';
import { ModsChecklist } from '../../../shared/mods-checklist/mods-checklist';

/** One or several mods. The choice applies when the panel closes, whichever way it does. */
@Component({
  selector: 'app-mods-filter',
  imports: [Button, Dropdown, Icon, ModsChecklist, PluralPipe, TranslocoPipe],
  templateUrl: './mods-filter.html',
  styleUrl: './mods-filter.scss',
})
export class ModsFilter {
  protected readonly icons = { mods: mdiPuzzle, open: mdiMenuDown };
  protected readonly panelId = 'analytics-mods-filter';
  private readonly analytics = inject(AnalyticsStore);
  private readonly checklist = viewChild.required(ModsChecklist);
  protected readonly mods = inject(ModsStore);

  /** Empty for every mod. */
  readonly uids = input.required<readonly string[]>();
  readonly uidsChange = output<string[]>();

  protected readonly draft = signal<ReadonlySet<string>>(new Set());
  protected readonly onlyMod = computed(() => {
    const [uid, ...others] = this.uids();
    return others.length === 0 ? this.analytics.findMod(uid) : undefined;
  });

  protected onToggle(event: ToggleEvent): void {
    if (event.newState === 'open') {
      this.draft.set(new Set(this.uids()));
      this.checklist().clearSearch();
      return;
    }
    const chosen = [...this.draft()].sort();
    if (chosen.join() !== [...this.uids()].sort().join()) {
      this.uidsChange.emit(chosen);
    }
  }

  protected clear(): void {
    this.draft.set(new Set());
  }
}
