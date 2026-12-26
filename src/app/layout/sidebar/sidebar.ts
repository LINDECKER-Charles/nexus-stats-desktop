import { Component, computed, inject } from '@angular/core';
import { RouterLink, RouterLinkActive } from '@angular/router';
import { IonRouterLinkWithHref } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';

import { PluralPipe } from '../../core/i18n/plural.pipe';
import { Translator } from '../../core/i18n/translator';
import { SessionStore } from '../../core/state/session.store';
import { CountBadge } from '../../shared/count-badge/count-badge';
import { Icon } from '../../shared/icon/icon';
import { MAIN_NAVIGATION, SETTINGS_NAVIGATION } from '../navigation';

/** Navigation of wide windows: 222 px, or icons only when space is short. */
@Component({
  selector: 'app-sidebar',
  imports: [
    CountBadge,
    Icon,
    IonRouterLinkWithHref,
    PluralPipe,
    RouterLink,
    RouterLinkActive,
    TranslocoPipe,
  ],
  templateUrl: './sidebar.html',
  styleUrl: './sidebar.scss',
  host: { role: 'navigation', '[attr.aria-label]': 'label()' },
})
export class Sidebar {
  private readonly translator = inject(Translator);
  protected readonly label = computed(() => this.translator.translate('nav.main'));
  protected readonly unread = inject(SessionStore).unread;
  protected readonly sections = [
    { name: 'main', items: MAIN_NAVIGATION },
    { name: 'settings', items: [SETTINGS_NAVIGATION] },
  ];
}
