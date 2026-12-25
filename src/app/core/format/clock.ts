import { computed, DestroyRef, inject, Injectable, signal } from '@angular/core';

import { toLocalDay } from './local-day';

const TICK_MS = 30_000;

/** Current time, refreshed often enough for "3 minutes ago" labels. */
@Injectable({ providedIn: 'root' })
export class Clock {
  private readonly time = signal(Date.now());

  readonly now = this.time.asReadonly();
  /** `YYYY-MM-DD` */
  readonly today = computed(() => toLocalDay(new Date(this.now())));

  constructor() {
    const timer = setInterval(() => {
      this.time.set(Date.now());
    }, TICK_MS);
    inject(DestroyRef).onDestroy(() => {
      clearInterval(timer);
    });
  }
}
