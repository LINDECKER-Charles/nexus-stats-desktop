import { Component, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiAlertOctagon, mdiCheckCircle, mdiClose, mdiInformation } from '@mdi/js';

import { Icon } from '../icon/icon';
import { Toasts } from './toasts';

@Component({
  selector: 'app-toast-outlet',
  imports: [Icon, TranslocoPipe],
  template: `
    @for (toast of toasts.visible(); track toast.id) {
      <div class="toast" [class]="'toast--' + toast.tone">
        <app-icon class="toast__icon" [path]="icons[toast.tone]" [size]="20" />
        <p class="toast__message">{{ toast.message }}</p>
        <button
          type="button"
          class="toast__close"
          [attr.aria-label]="'common.close' | transloco"
          (click)="toasts.dismiss(toast.id)"
        >
          <app-icon [path]="close" [size]="16" />
        </button>
      </div>
    }
  `,
  styleUrl: './toast-outlet.scss',
  host: { role: 'status', 'aria-live': 'polite' },
})
export class ToastOutlet {
  protected readonly toasts = inject(Toasts);
  protected readonly icons = {
    success: mdiCheckCircle,
    info: mdiInformation,
    danger: mdiAlertOctagon,
  };
  protected readonly close = mdiClose;
}
