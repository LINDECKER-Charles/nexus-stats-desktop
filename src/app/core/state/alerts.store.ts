import { computed, inject, Injectable, signal } from '@angular/core';

import type { AlertRule } from '../ipc/bindings/AlertRule';
import type { AlertRuleDraft } from '../ipc/bindings/AlertRuleDraft';
import { rejectingWithIpcError } from '../ipc/ipc-error';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { apiResource } from './api-resource';

@Injectable({ providedIn: 'root' })
export class AlertsStore {
  private readonly api = inject(NexusStatsApi);
  private readonly resource = apiResource<null, AlertRule[]>(() => this.api.alertRules());
  private readonly pendingCommands = signal(0);

  readonly state = this.resource.state;
  readonly status = this.resource.status;
  readonly data = this.resource.data;
  readonly error = this.resource.error;
  readonly saving = computed(() => this.pendingCommands() > 0);

  load(): Promise<void> {
    return this.resource.load(null);
  }

  refresh(): Promise<void> {
    return this.resource.refresh();
  }

  /** @param id `null` to create a rule. */
  save(id: number | null, draft: AlertRuleDraft): Promise<AlertRule> {
    return this.command(() => this.api.saveAlertRule(id, draft));
  }

  setEnabled(rule: AlertRule, enabled: boolean): Promise<AlertRule> {
    const draft = { modUid: rule.mod?.uid ?? null, trigger: rule.trigger, enabled };
    return this.save(rule.id, draft);
  }

  remove(id: number): Promise<void> {
    return this.command(() => this.api.deleteAlertRule(id));
  }

  private async command<T>(run: () => Promise<T>): Promise<T> {
    this.pendingCommands.update((count) => count + 1);
    try {
      return await rejectingWithIpcError(run);
    } finally {
      // Also on failure: a toggle must fall back to what is really stored.
      await this.resource.refresh();
      this.pendingCommands.update((count) => count - 1);
    }
  }
}
