import { Component, input } from '@angular/core';

/**
 * Introduction of a page: the top bar already shows its name, so this only adds a sentence and the
 * main actions (projected).
 */
@Component({
  selector: 'app-page-header',
  template: `
    <div class="page-header__text">
      @if (description()) {
        <p class="nsd-body-md nsd-subdued">{{ description() }}</p>
      }
    </div>
    <div class="page-header__actions"><ng-content /></div>
  `,
  styles: `
    :host {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      justify-content: space-between;
      gap: 12px 24px;
      margin-bottom: 24px;
    }

    .page-header__text {
      flex: 1 1 240px;
      min-width: 0;
    }

    .page-header__actions {
      display: flex;
      flex-wrap: wrap;
      gap: 8px;

      &:empty {
        display: none;
      }
    }
  `,
})
export class PageHeader {
  readonly description = input<string>('');
}
