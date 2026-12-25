import { Component, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiAlertOctagon } from '@mdi/js';

import type { ErrorCode } from '../../core/ipc/bindings/ErrorCode';
import { Icon } from '../../shared/icon/icon';

/** A failure that does not come from what was typed: the same button tries again. */
@Component({
  selector: 'app-failure-notice',
  imports: [Icon, TranslocoPipe],
  template: `
    <app-icon class="icon" [path]="alertIcon" [size]="20" />
    <p>
      <strong class="title">{{ 'errors.' + code() + '.title' | transloco }}</strong>
      {{ 'errors.' + code() + '.message' | transloco }}
    </p>
  `,
  styles: `
    :host {
      display: flex;
      align-items: flex-start;
      gap: 8px;
      padding: 12px;
      border-radius: var(--nsd-radius-lg);
      background: var(--nsd-surface-translucent-low);
      text-align: left;
    }

    .icon {
      color: var(--nsd-danger-strong);
    }

    .title {
      display: block;
      color: var(--nsd-text-strong);
      font-weight: 600;
    }
  `,
  host: { role: 'alert' },
})
export class FailureNotice {
  protected readonly alertIcon = mdiAlertOctagon;

  readonly code = input.required<ErrorCode>();
}
