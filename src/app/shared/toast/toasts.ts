import { inject, Injectable, signal, untracked } from '@angular/core';
import { takeUntilDestroyed } from '@angular/core/rxjs-interop';

import { Translator } from '../../core/i18n/translator';
import { toIpcError } from '../../core/ipc/ipc-error';
import { ActiveProfile } from '../../core/state/active-profile';

export type ToastTone = 'success' | 'info' | 'danger';

export interface Toast {
  readonly id: number;
  readonly tone: ToastTone;
  readonly message: string;
}

const DURATION_MS = 5_000;
const MAX_VISIBLE = 3;

/** Short feedback at the bottom of the window. */
@Injectable({ providedIn: 'root' })
export class Toasts {
  private readonly translator = inject(Translator);
  private readonly profile = inject(ActiveProfile);
  private readonly stack = signal<readonly Toast[]>([]);
  private nextId = 0;

  readonly visible = this.stack.asReadonly();

  constructor() {
    // Read under another profile, they would seem to be about it. What is said of the change itself
    // comes after it.
    this.profile.changed$.pipe(takeUntilDestroyed()).subscribe(() => {
      this.stack.set([]);
    });
  }

  /** @param message already translated. */
  show(message: string, tone: ToastTone = 'info'): void {
    const toast: Toast = { id: this.nextId++, tone, message };
    this.stack.update((stack) => [...stack, toast].slice(-MAX_VISIBLE));
    setTimeout(() => {
      this.dismiss(toast.id);
    }, DURATION_MS);
  }

  success(message: string): void {
    this.show(message, 'success');
  }

  /** @param error anything thrown by a store. */
  showError(error: unknown): void {
    const { code } = toIpcError(error);
    const title = this.translator.translate(`errors.${code}.title`);
    const message = this.translator.translate(`errors.${code}.message`);
    this.show(`${title}. ${message}`, 'danger');
  }

  /**
   * For what an action does to the profile now on screen: says nothing once another one is shown.
   * To be called before the action.
   */
  ofProfile(): Pick<Toasts, 'success' | 'showError'> {
    const memberId = untracked(this.profile.memberId);
    const isStillShown = () => memberId === untracked(this.profile.memberId);
    return {
      success: (message) => {
        if (isStillShown()) {
          this.success(message);
        }
      },
      showError: (error) => {
        if (isStillShown()) {
          this.showError(error);
        }
      },
    };
  }

  dismiss(id: number): void {
    this.stack.update((stack) => stack.filter((toast) => toast.id !== id));
  }
}
