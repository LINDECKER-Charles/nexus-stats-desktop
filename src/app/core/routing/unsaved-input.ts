import { DestroyRef, inject, Injectable } from '@angular/core';

import type { Leavable } from './leave.guard';

/**
 * Pages holding something that the user would lose. Those that are left through the router are
 * asked by `confirmLeaving`; a change of profile builds the pages again without any navigation.
 */
@Injectable({ providedIn: 'root' })
export class UnsavedInput {
  private readonly pages = new Set<Leavable>();

  /** To be called from the constructor of the page. */
  watch(page: Leavable): void {
    this.pages.add(page);
    inject(DestroyRef).onDestroy(() => this.pages.delete(page));
  }

  /** Answers right away when nothing would be lost, so that requests stay in their order. */
  mayLose(): boolean | Promise<boolean> {
    // Asking several at once is no issue: a page left behind is always empty.
    const answers = [...this.pages].map((page) => page.canLeave());
    return answers.every((answer) => answer === true)
      ? true
      : Promise.all(answers.map((answer) => Promise.resolve(answer))).then((all) =>
          all.every(Boolean),
        );
  }
}
