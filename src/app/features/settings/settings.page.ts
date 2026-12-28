import { Component, inject } from '@angular/core';

import { SessionStore } from '../../core/state/session.store';
import { Page } from '../../shared/page/page';
import { AboutPanel } from './about-panel';
import { LanguagePanel } from './language-panel';
import { NotificationsPanel } from './notifications-panel';
import { PlatformsPanel } from './platforms-panel';
import { ProfilesPanel } from './profiles-panel';
import { SettingsEditor } from './settings-editor';
import { SyncPanel } from './sync-panel';
import { SystemPanel } from './system-panel';
import { VideosPanel } from './videos-panel';

/** The session is loaded before the shell shows any page, so there is nothing to wait for. */
@Component({
  selector: 'app-settings-page',
  imports: [
    AboutPanel,
    LanguagePanel,
    NotificationsPanel,
    Page,
    PlatformsPanel,
    ProfilesPanel,
    SyncPanel,
    SystemPanel,
    VideosPanel,
  ],
  providers: [SettingsEditor],
  template: `
    <app-page narrow>
      <div class="sections">
        <app-profiles-panel />
        <app-platforms-panel />
        @if (editor.settings(); as settings) {
          <app-videos-panel [settings]="settings" />
          <app-language-panel [settings]="settings" />
          <app-sync-panel [settings]="settings" />
          <app-notifications-panel [settings]="settings" />
          @if (session.isDesktop()) {
            <app-system-panel [settings]="settings" />
          }
        }
        <app-about-panel />
      </div>
    </app-page>
  `,
  styles: `
    .sections {
      display: grid;
      gap: 32px;
    }
  `,
})
export class SettingsPage {
  protected readonly session = inject(SessionStore);
  protected readonly editor = inject(SettingsEditor);
}
