import { Injectable, signal } from '@angular/core';

import type { ModRef } from '../../core/ipc/bindings/ModRef';

/** A picture revealed once stays visible everywhere until the app is closed. */
@Injectable({ providedIn: 'root' })
export class AdultContent {
  private readonly revealed = signal<ReadonlySet<string>>(new Set());

  isHidden(mod: ModRef): boolean {
    return mod.adultContent && !this.revealed().has(mod.uid);
  }

  reveal(mod: ModRef): void {
    this.revealed.update((uids) => new Set(uids).add(mod.uid));
  }
}
