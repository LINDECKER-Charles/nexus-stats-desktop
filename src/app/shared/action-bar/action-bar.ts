import { Component } from '@angular/core';

/**
 * What a long form ends with, always at hand at the bottom of the page. Project the button with
 * `barAction`, and what to say about the form before it. The theme keeps the fields of the page
 * clear of it when they take the focus.
 */
@Component({
  selector: 'app-action-bar',
  template: `
    <div class="text"><ng-content /></div>
    <ng-content select="[barAction]" />
  `,
  styles: `
    :host {
      position: sticky;
      bottom: 0;
      z-index: 1;
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 16px;
      margin-top: 8px;
      padding: 12px 16px;
      border-top: 1px solid var(--nsd-stroke-weak);
      border-radius: var(--nsd-radius-sm);
      background: var(--nsd-surface-mid);
    }

    .text {
      min-width: 0;
    }
  `,
})
export class ActionBar {}
