import { computed, inject, Injectable, signal } from '@angular/core';

import type { AlertRule } from '../ipc/bindings/AlertRule';
import type { AlertRuleDraft } from '../ipc/bindings/AlertRuleDraft';
import { rejectingWithIpcError } from '../ipc/ipc-error';
import { NexusStatsApi } from '../ipc/nexus-stats-api';
import { ActiveProfile } from './active-profile';
import { apiResource } from './api-resource';

@Injectable({ providedIn: 'root' })
export class AlertsStore {
  private readonly api = inject(NexusStatsApi);
  private readonly profile = inject(ActiveProfile);
  private readonly resource = apiResource<null, AlertRule[]>((memberId) =>
    this.api.alertRules(memberId),
  );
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

  // The caller names the profile that it showed: every one has rules with the same ids.

  /** @param id `null` to create a rule. */
  save(memberId: number, id: number | null, draft: AlertRuleDraft): Promise<AlertRule> {
    return this.command(memberId, () => this.api.saveAlertRule(memberId, id, draft));
  }

  setEnabled(memberId: number, rule: AlertRule, enabled: boolean): Promise<AlertRule> {
    const draft = { modUid: rule.mod?.uid ?? null, trigger: rule.trigger, enabled };
    return this.save(memberId, rule.id, draft);
  }

  remove(memberId: number, id: number): Promise<void> {
    return this.command(memberId, () => this.api.deleteAlertRule(memberId, id));
  }

  private async command<T>(memberId: number, run: () => Promise<T>): Promise<T> {
    this.pendingCommands.update((count) => count + 1);
    try {
      return await rejectingWithIpcError(run);
    } finally {
      // Also on failure: a toggle must fall back to what is really stored.
      if (this.profile.isActive(memberId)) {
        await this.resource.refresh();
      }
      this.pendingCommands.update((count) => count - 1);
    }
  }
}
