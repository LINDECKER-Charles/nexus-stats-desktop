import { Injectable } from '@angular/core';
import { Subject } from 'rxjs';

/** Tells the stores that what they hold belongs to an account that is no longer tracked. */
@Injectable({ providedIn: 'root' })
export class AccountEvents {
  private readonly changes = new Subject<void>();

  readonly changed$ = this.changes.asObservable();

  notifyChanged(): void {
    this.changes.next();
  }
}
