import { Component, inject, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { Button } from '../button/button';
import { DialogRef } from './dialog-ref';
import { ModalFrame } from './modal-frame';

export type ConfirmTone = 'primary' | 'danger';

@Component({
  selector: 'app-confirm-dialog',
  imports: [Button, ModalFrame, TranslocoPipe],
  template: `
    <app-modal-frame [heading]="heading()" (closed)="answer(false)">
      <p class="nsd-body-md">{{ message() }}</p>
      <ng-container modalFooter>
        <button type="button" appButton (click)="answer(false)">
          {{ 'common.cancel' | transloco }}
        </button>
        <button type="button" [appButton]="tone()" (click)="answer(true)">
          {{ confirmLabel() }}
        </button>
      </ng-container>
    </app-modal-frame>
  `,
})
export class ConfirmDialog {
  private readonly dialog = inject(DialogRef);

  readonly heading = input.required<string>();
  readonly message = input.required<string>();
  readonly confirmLabel = input.required<string>();
  readonly tone = input<ConfirmTone>('primary');

  protected answer(confirmed: boolean): void {
    this.dialog.close(confirmed);
  }
}
