import { computed, inject, Injectable, signal } from '@angular/core';

import { LanguageService } from '../../core/i18n/language.service';
import { Translator } from '../../core/i18n/translator';
import type { Settings } from '../../core/ipc/bindings/Settings';
import { SessionStore } from '../../core/state/session.store';
import { Toasts } from '../../shared/toast/toasts';

interface Change {
  readonly values: Partial<Settings>;
}

/**
 * Saves each setting as soon as it changes. The new value shows at once and falls back to the
 * stored one when it cannot be saved.
 */
@Injectable()
export class SettingsEditor {
  private readonly session = inject(SessionStore);
  private readonly language = inject(LanguageService);
  private readonly translator = inject(Translator);
  private readonly toasts = inject(Toasts);
  private readonly pending = signal<readonly Change[]>([]);
  private queue: Promise<void> = Promise.resolve();
  private confirmation: number | undefined;

  readonly settings = computed<Settings | null>(() => {
    const stored = this.session.settings();
    return (
      stored &&
      this.pending().reduce<Settings>((merged, { values }) => ({ ...merged, ...values }), stored)
    );
  });

  /** Never rejects: a failure is shown to the user. */
  save(values: Partial<Settings>): Promise<void> {
    const change: Change = { values };
    this.pending.update((changes) => [...changes, change]);
    // One at a time: the whole settings are sent, so two at once would undo each other.
    this.queue = this.queue.then(() => this.store(change));
    return this.queue;
  }

  private async store(change: Change): Promise<void> {
    try {
      await this.session.updateSettings(change.values);
      // The confirmation must be written in the language just chosen.
      await this.language.init();
      this.confirm();
    } catch (error) {
      this.toasts.showError(error);
    } finally {
      this.pending.update((changes) => changes.filter((other) => other !== change));
    }
  }

  /** Replaces the previous confirmation rather than piling them up. */
  private confirm(): void {
    if (this.confirmation !== undefined) {
      this.toasts.dismiss(this.confirmation);
    }
    this.toasts.success(this.translator.translate('settings.saved'));
    this.confirmation = this.toasts.visible().at(-1)?.id;
  }
}
