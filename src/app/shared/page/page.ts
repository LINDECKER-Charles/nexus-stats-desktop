import { booleanAttribute, Component, inject, input, viewChild } from '@angular/core';
import {
  IonContent,
  IonRefresher,
  IonRefresherContent,
  type RefresherCustomEvent,
} from '@ionic/angular';

import { SessionStore } from '../../core/state/session.store';
import { SyncStore } from '../../core/state/sync.store';

/**
 * Scrolling area and gutters of a page of the shell. On a phone, pulling down synchronises.
 */
@Component({
  selector: 'app-page',
  imports: [IonContent, IonRefresher, IonRefresherContent],
  template: `
    <ion-content>
      @if (!session.isDesktop()) {
        <ion-refresher slot="fixed" (ionRefresh)="refresh($event)">
          <ion-refresher-content refreshingSpinner="crescent" />
        </ion-refresher>
      }
      <div class="page__container" [class.page__container--narrow]="narrow()">
        <ng-content />
      </div>
    </ion-content>
  `,
  styles: `
    :host {
      display: flex;
      flex: 1;
      flex-direction: column;
      min-height: 0;
    }

    .page__container {
      // Lets a backdrop sit behind the content without leaving the page.
      isolation: isolate;
      max-width: calc(var(--nsd-content-max) + 2 * var(--nsd-content-gutter));
      margin: 0 auto;
      padding: 24px var(--nsd-content-gutter) 40px;
    }

    .page__container--narrow {
      max-width: calc(672px + 2 * var(--nsd-content-gutter));
    }
  `,
})
export class Page {
  protected readonly session = inject(SessionStore);
  private readonly sync = inject(SyncStore);
  private readonly content = viewChild.required(IonContent);

  /** One 672 px column, for forms and settings. */
  readonly narrow = input(false, { transform: booleanAttribute });

  scrollToTop(): Promise<void> {
    return this.content().scrollToTop();
  }

  protected async refresh(event: RefresherCustomEvent): Promise<void> {
    try {
      await this.sync.syncNow();
    } catch {
      // The shell banner reports the failure of the latest synchronisation.
    } finally {
      await event.target.complete();
    }
  }
}
