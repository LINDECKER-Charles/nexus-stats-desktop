import { Component, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiClose } from '@mdi/js';

import { Button } from '../button/button';
import { Icon } from '../icon/icon';

/**
 * Header, scrolling body and footer of a dialog opened with `Dialogs`. Project the buttons with
 * `modalFooter`.
 */
@Component({
  selector: 'app-modal-frame',
  imports: [Button, Icon, TranslocoPipe],
  template: `
    <header class="modal__header">
      <h2 class="nsd-heading-xs">{{ heading() }}</h2>
      <button
        type="button"
        appButton="tertiary"
        size="sm"
        shape="icon"
        [attr.aria-label]="'common.close' | transloco"
        (click)="closed.emit()"
      >
        <app-icon [path]="close" [size]="20" />
      </button>
    </header>
    <div class="modal__body"><ng-content /></div>
    <footer class="modal__footer"><ng-content select="[modalFooter]" /></footer>
  `,
  styleUrl: './modal-frame.scss',
})
export class ModalFrame {
  protected readonly close = mdiClose;

  readonly heading = input.required<string>();
  readonly closed = output();
}
