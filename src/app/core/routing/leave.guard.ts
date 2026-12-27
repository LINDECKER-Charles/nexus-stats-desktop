import type { CanDeactivateFn } from '@angular/router';

/** A page that may hold something the user would lose by leaving it. */
export interface Leavable {
  canLeave(): boolean | Promise<boolean>;
}

export const confirmLeaving: CanDeactivateFn<Leavable> = (page) => page.canLeave();
