import { Component, inject } from '@angular/core';

import { SessionStore } from '../../core/state/session.store';
import { TranslocoPipe } from '@jsverse/transloco';
import { UpdateStore } from '../../layout/update-control';
import { Button } from '../../shared/button/button';
import { SyncAccount } from '../../layout/sync-account';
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
    Button,
    TranslocoPipe,
    SyncAccount,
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
        <div class="account">
          <app-sync-account />
          @if (session.isDesktop()) {
            <div class="updates">
              <div aria-live="polite">
                <strong>{{ 'updates.section' | transloco }}</strong>
                <p class="nsd-body-sm nsd-subdued">
                  {{ 'settings.about.version' | transloco: { version: session.appVersion() } }} ·
                  @if (updates.checking()) {
                    {{ 'updates.checking' | transloco }}
                  } @else if (updates.failed()) {
                    {{ 'updates.checkFailed' | transloco }}
                  } @else if (updates.version(); as version) {
                    {{ 'updates.available' | transloco: { version } }}
                  } @else {
                    {{ 'updates.current' | transloco }}
                  }
                </p>
              </div>
              @if (updates.version(); as version) {
                <button
                  type="button"
                  appButton="primary"
                  [blocked]="updates.checking()"
                  [busy]="updates.busy()"
                  (click)="updates.install(version)"
                >
                  {{ 'updates.title' | transloco: { version } }}
                </button>
              } @else {
                <button
                  type="button"
                  appButton="secondary"
                  [busy]="updates.checking()"
                  (click)="updates.check()"
                >
                  {{ 'updates.check' | transloco }}
                </button>
              }
            </div>
          }
        </div>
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
    .updates {
      display: flex;
      flex-wrap: wrap;
      gap: 12px;
      align-items: center;
      justify-content: space-between;
      margin-top: 12px;
      padding: 12px 16px;
      background: var(--nsd-surface-translucent-low);
      border-radius: var(--nsd-radius-sm);
    }
    .sections {
      display: grid;
      gap: 32px;
    }
  `,
})
export class SettingsPage {
  protected readonly updates = inject(UpdateStore);
  protected readonly session = inject(SessionStore);
  protected readonly editor = inject(SettingsEditor);
}
