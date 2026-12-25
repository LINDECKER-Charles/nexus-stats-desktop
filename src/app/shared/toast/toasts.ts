import { inject, Injectable, signal } from '@angular/core';

import { Translator } from '../../core/i18n/translator';
import { toIpcError } from '../../core/ipc/ipc-error';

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
  private readonly stack = signal<readonly Toast[]>([]);
  private nextId = 0;

  readonly visible = this.stack.asReadonly();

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

  dismiss(id: number): void {
    this.stack.update((stack) => stack.filter((toast) => toast.id !== id));
  }
}
