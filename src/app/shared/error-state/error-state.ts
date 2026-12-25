import { booleanAttribute, Component, computed, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiAlertOctagon, mdiRefresh } from '@mdi/js';

import type { TranslationKey } from '../../core/i18n/translation-key';
import type { IpcError } from '../../core/ipc/bindings/IpcError';
import { Button } from '../button/button';
import { EmptyState } from '../empty-state/empty-state';
import { Icon } from '../icon/icon';

/** Something could not be loaded: says why and offers to try again. */
@Component({
  selector: 'app-error-state',
  imports: [Button, EmptyState, Icon, TranslocoPipe],
  template: `
    <app-empty-state
      role="alert"
      [icon]="icons.alert"
      [heading]="title() | transloco"
      [message]="message() | transloco"
      [compact]="compact()"
    >
      @if (retryable()) {
        <button type="button" appButton [busy]="busy()" (click)="retry.emit()">
          <app-icon [path]="icons.retry" />
          {{ 'common.retry' | transloco }}
        </button>
      }
    </app-empty-state>
  `,
})
export class ErrorState {
  protected readonly icons = { alert: mdiAlertOctagon, retry: mdiRefresh };

  readonly error = input.required<IpcError>();
  readonly retryable = input(true, { transform: booleanAttribute });
  readonly busy = input(false, { transform: booleanAttribute });
  readonly compact = input(false, { transform: booleanAttribute });
  readonly retry = output();

  protected readonly title = computed<TranslationKey>(() => `errors.${this.error().code}.title`);
  protected readonly message = computed<TranslationKey>(
    () => `errors.${this.error().code}.message`,
  );
}
