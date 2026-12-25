import { Directive, inject, input } from '@angular/core';

import { SessionStore } from '../../core/state/session.store';
import { Toasts } from '../toast/toasts';

/** Opens a Nexus Mods or project page in the system browser instead of the app window. */
@Directive({
  selector: 'a[appExternalLink]',
  host: {
    '[attr.href]': 'url()',
    rel: 'noopener',
    '(click)': 'open($event)',
    '(auxclick)': 'openOnMiddleClick($event)',
  },
})
export class ExternalLink {
  private readonly session = inject(SessionStore);
  private readonly toasts = inject(Toasts);

  readonly url = input.required<string>({ alias: 'appExternalLink' });

  /** The app refuses new windows, so the default action would do nothing. */
  protected openOnMiddleClick(event: MouseEvent): void {
    if (event.button === 1) {
      void this.open(event);
    }
  }

  protected async open(event: Event): Promise<void> {
    event.preventDefault();
    try {
      await this.session.openExternal(this.url());
    } catch (error) {
      this.toasts.showError(error);
    }
  }
}
