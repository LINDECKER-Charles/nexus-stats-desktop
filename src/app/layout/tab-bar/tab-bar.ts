import { Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';
import { IonRouterLinkWithHref } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';

import { PluralPipe } from '../../core/i18n/plural.pipe';
import { currentUrl } from '../../core/routing/current-url';
import { SessionStore } from '../../core/state/session.store';
import { CountBadge } from '../../shared/count-badge/count-badge';
import { Icon } from '../../shared/icon/icon';
import { navigationItemFor, TAB_NAVIGATION, tabFor } from '../navigation';

/** Navigation of phones and narrow windows. */
@Component({
  selector: 'app-tab-bar',
  imports: [CountBadge, Icon, IonRouterLinkWithHref, PluralPipe, RouterLink, TranslocoPipe],
  template: `
    <nav class="tabs" [attr.aria-label]="'nav.main' | transloco">
      @for (item of items; track item.path) {
        <a
          class="tab"
          [class.is-active]="item.path === active()"
          [attr.aria-current]="currentOf(item.path)"
          routerDirection="root"
          [routerLink]="item.path"
        >
          <span class="tab__icon">
            <app-icon [path]="item.icon" [size]="24" />
            @if (item.badge === 'unread' && unread() > 0) {
              <app-count-badge
                class="tab__badge"
                tone="accent"
                aria-hidden="true"
                [value]="unread()"
                [max]="99"
              />
            }
          </span>
          <span class="tab__label">{{ item.shortLabel ?? item.label | transloco }}</span>
          @if (item.badge === 'unread' && unread() > 0) {
            <span class="nsd-sr-only">, {{ unread() | plural: 'units.unread' }}</span>
          }
        </a>
      }
    </nav>
  `,
  styleUrl: './tab-bar.scss',
})
export class TabBar {
  protected readonly unread = inject(SessionStore).unread;
  protected readonly items = TAB_NAVIGATION;
  private readonly url = currentUrl();
  protected readonly active = computed(() => tabFor(this.url()));

  /** Highlighted without being the page itself when it only leads there. */
  protected currentOf(path: string): 'page' | 'true' | null {
    if (path !== this.active()) {
      return null;
    }
    return path === navigationItemFor(this.url())?.path ? 'page' : 'true';
  }
}
