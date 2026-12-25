import { Component, input } from '@angular/core';

/** A setting: its name and explanation, with the control projected on the right. */
@Component({
  selector: 'app-setting-row',
  template: `
    <div class="text">
      <p class="nsd-body-md nsd-strong">{{ label() }}</p>
      @if (hint()) {
        <p class="nsd-body-sm nsd-subdued">{{ hint() }}</p>
      }
    </div>
    <ng-content />
  `,
  styles: `
    :host {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      justify-content: space-between;
      gap: 8px 16px;
      padding: 12px 0;
    }

    :host(:not(:first-of-type)) {
      border-top: 1px solid var(--nsd-stroke-weak);
    }

    /* The padding of the panel is enough around the first and the last row. */
    :host(:first-of-type) {
      margin-top: -12px;
    }

    :host(:last-of-type) {
      margin-bottom: -12px;
    }

    .text {
      flex: 1 1 200px;
      min-width: 0;
    }
  `,
})
export class SettingRow {
  readonly label = input.required<string>();
  readonly hint = input('');
}
