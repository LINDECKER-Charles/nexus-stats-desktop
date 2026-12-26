import { inject, Injectable, signal } from '@angular/core';

import type { AlertRule } from '../../core/ipc/bindings/AlertRule';
import { ActiveProfile } from '../../core/state/active-profile';
import { AlertsStore } from '../../core/state/alerts.store';
import { Toasts } from '../../shared/toast/toasts';

/**
 * Turns rules on and off. The switch moves at once, and one command at a time is sent for each
 * rule: the last choice wins whatever the order of the answers.
 */
@Injectable()
export class RuleSwitches {
  private readonly alerts = inject(AlertsStore);
  private readonly profile = inject(ActiveProfile);
  private readonly toasts = inject(Toasts);
  private readonly wanted = signal<ReadonlyMap<number, boolean>>(new Map());

  isOn(rule: AlertRule): boolean {
    return this.wanted().get(rule.id) ?? rule.enabled;
  }

  /** Never rejects: a failure is shown to the user. */
  async set(id: number, enabled: boolean): Promise<void> {
    const toasts = this.toasts.ofProfile();
    const saving = this.wanted().has(id);
    this.wanted.update((wanted) => new Map(wanted).set(id, enabled));
    if (saving) {
      return;
    }
    try {
      await this.save(id);
    } catch (error) {
      toasts.showError(error);
    } finally {
      this.wanted.update((wanted) => new Map([...wanted].filter(([key]) => key !== id)));
    }
  }

  /**
   * Reads the rule again each time: it may have been edited or deleted meanwhile. Stops when the
   * profile changes: another one has rules with the same ids.
   */
  private async save(id: number): Promise<void> {
    const memberId = this.profile.require();
    let saved: boolean | undefined;
    let rule = this.find(id);
    while (rule && this.isOn(rule) !== saved && this.profile.isActive(memberId)) {
      saved = this.isOn(rule);
      await this.alerts.setEnabled(memberId, rule, saved);
      rule = this.find(id);
    }
  }

  private find(id: number): AlertRule | undefined {
    return this.alerts.data()?.find((rule) => rule.id === id);
  }
}
