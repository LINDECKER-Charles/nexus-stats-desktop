import { Component, inject } from '@angular/core';
import { RouterLink } from '@angular/router';
import { IonRouterLinkWithHref } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiCog, mdiOpenInNew } from '@mdi/js';

import { SessionStore } from '../../core/state/session.store';
import { Avatar } from '../../shared/avatar/avatar';
import { Dropdown } from '../../shared/dropdown/dropdown';
import { ExternalLink } from '../../shared/external-link/external-link';
import { Icon } from '../../shared/icon/icon';

@Component({
  selector: 'app-account-menu',
  imports: [Avatar, Dropdown, ExternalLink, Icon, IonRouterLinkWithHref, RouterLink, TranslocoPipe],
  template: `
    @if (account(); as owner) {
      <button
        #trigger
        type="button"
        class="account"
        popovertarget="nsd-account-menu"
        [attr.aria-label]="('nav.account' | transloco) + ': ' + owner.name"
        [attr.aria-expanded]="menu.isOpen()"
      >
        <app-avatar [src]="owner.avatarUrl" />
        <span class="account__name">{{ owner.name }}</span>
      </button>

      <div #menu="appDropdown" id="nsd-account-menu" dropdownAlign="end" [appDropdown]="trigger">
        <p class="account__heading">{{ owner.name }}</p>
        <a class="nsd-dropdown__item" [appExternalLink]="owner.profileUrl">
          <app-icon [path]="icons.external" />
          {{ 'nav.viewProfile' | transloco }}
        </a>
        <a class="nsd-dropdown__item" routerLink="/settings" routerDirection="root">
          <app-icon [path]="icons.settings" />
          {{ 'nav.settings' | transloco }}
        </a>
      </div>
    }
  `,
  styleUrl: './account-menu.scss',
})
export class AccountMenu {
  protected readonly account = inject(SessionStore).account;
  protected readonly icons = { external: mdiOpenInNew, settings: mdiCog };
}
