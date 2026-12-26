import { Injectable, signal, untracked } from '@angular/core';
import { Subject } from 'rxjs';

import type { IpcError } from '../ipc/bindings/IpcError';

/**
 * Profile on screen. The stores name it in every request, and forget what they hold as soon as it
 * changes. Set by `SessionStore` only.
 */
@Injectable({ providedIn: 'root' })
export class ActiveProfile {
  private readonly current = signal<number | null>(null);
  private readonly changes = new Subject<void>();

  /** `null` until a first account is followed. */
  readonly memberId = this.current.asReadonly();
  /** Emits before anything can be drawn or requested for the new profile. */
  readonly changed$ = this.changes.asObservable();

  set(memberId: number | null): void {
    if (memberId !== untracked(this.current)) {
      this.current.set(memberId);
      this.changes.next();
    }
  }

  isActive(memberId: number): boolean {
    return untracked(this.current) === memberId;
  }

  /** Throws an `IpcError` when there is none. */
  require(): number {
    const memberId = untracked(this.current);
    if (memberId === null) {
      const error: IpcError = { code: 'notTracking', message: 'no profile is active' };
      throw error;
    }
    return memberId;
  }
}
