import { Component, computed, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiCancel, mdiCheckCircleOutline, mdiHelpCircleOutline, mdiAccountRemove } from '@mdi/js';

import type { Account } from '../../core/ipc/bindings/Account';
import { Icon } from '../icon/icon';

@Component({
  selector: 'app-nexus-status',
  imports: [Icon, TranslocoPipe],
  host: { '[class.banned]': "status() === 'banned'" },
  template: `
    <app-icon [size]="14" [path]="icons[key()]" />
    Nexus Mods · {{ 'nexusStatus.' + key() | transloco }}
  `,
  styles: `
    :host {
      display: inline-flex;
      align-items: center;
      gap: 5px;
      color: var(--nsd-text-moderate);
      font-size: 12px;
      font-weight: 500;
      line-height: 18px;
    }

    :host(.banned) {
      color: var(--nsd-danger-text);
    }
  `,
})
export class NexusStatus {
  readonly status = input.required<Account['nexusStatus']>();
  protected readonly key = computed(() => this.status() ?? 'unknown');
  protected readonly icons = {
    banned: mdiCancel,
    deleted: mdiAccountRemove,
    notBanned: mdiCheckCircleOutline,
    unknown: mdiHelpCircleOutline,
  };
}
