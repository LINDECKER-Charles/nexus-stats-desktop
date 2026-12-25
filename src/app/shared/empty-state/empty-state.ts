import { booleanAttribute, Component, input } from '@angular/core';

import { Icon } from '../icon/icon';

/** Project a button to offer a way out. */
@Component({
  selector: 'app-empty-state',
  imports: [Icon],
  template: `
    <span class="empty__icon"><app-icon [path]="icon()" [size]="compact() ? 32 : 48" /></span>
    <div class="empty__text">
      <p class="nsd-body-lg nsd-semibold nsd-strong">{{ heading() }}</p>
      @if (message()) {
        <p class="nsd-body-md nsd-subdued">{{ message() }}</p>
      }
    </div>
    <ng-content />
  `,
  styles: `
    :host {
      display: flex;
      flex-direction: column;
      align-items: center;
      gap: 16px;
      padding: 112px 16px;
      text-align: center;
    }

    :host(.is-compact) {
      padding: 32px 16px;
    }

    .empty__icon {
      display: flex;
      align-items: center;
      justify-content: center;
      width: 80px;
      height: 80px;
      border-radius: var(--nsd-radius-full);
      background: var(--nsd-surface-translucent-mid);
      color: var(--nsd-text-translucent-weak);

      :host(.is-compact) & {
        width: 56px;
        height: 56px;
      }
    }

    .empty__text {
      display: grid;
      gap: 4px;
      max-width: 448px;
    }
  `,
  host: { '[class.is-compact]': 'compact()' },
})
export class EmptyState {
  readonly icon = input.required<string>();
  readonly heading = input.required<string>();
  readonly message = input('');
  /** Inside a panel. */
  readonly compact = input(false, { transform: booleanAttribute });
}
