import { Component, inject, input, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiBellRing } from '@mdi/js';

import { Translator } from '../../core/i18n/translator';
import type { Settings } from '../../core/ipc/bindings/Settings';
import { SessionStore } from '../../core/state/session.store';
import { Button } from '../../shared/button/button';
import { Icon } from '../../shared/icon/icon';
import { Panel } from '../../shared/panel/panel';
import { Switch } from '../../shared/switch/switch';
import { Toasts } from '../../shared/toast/toasts';
import { SettingRow } from './setting-row';
import { SettingsEditor } from './settings-editor';
import { TimeField } from './time-field';

@Component({
  selector: 'app-notifications-panel',
  imports: [Button, Icon, Panel, SettingRow, Switch, TimeField, TranslocoPipe],
  template: `
    <app-panel [heading]="'settings.notifications.title' | transloco">
      <app-setting-row
        [label]="'settings.notifications.enabled' | transloco"
        [hint]="'settings.notifications.enabledHint' | transloco"
      >
        <app-switch
          [checked]="settings().notificationsEnabled"
          [label]="'settings.notifications.enabled' | transloco"
          (toggled)="editor.save({ notificationsEnabled: $event })"
        />
      </app-setting-row>
      <app-setting-row
        [label]="'settings.notifications.dailyDigest' | transloco"
        [hint]="'settings.notifications.dailyDigestHint' | transloco"
      >
        <app-switch
          [checked]="settings().dailyDigestEnabled"
          [disabled]="!settings().notificationsEnabled"
          [label]="'settings.notifications.dailyDigest' | transloco"
          (toggled)="editor.save({ dailyDigestEnabled: $event })"
        />
      </app-setting-row>
      <app-setting-row [label]="'settings.notifications.dailyDigestTime' | transloco">
        <app-time-field
          [value]="settings().dailyDigestTime"
          [disabled]="!settings().notificationsEnabled || !settings().dailyDigestEnabled"
          [label]="'settings.notifications.dailyDigestTime' | transloco"
          (changed)="editor.save({ dailyDigestTime: $event })"
        />
      </app-setting-row>
      <app-setting-row
        [label]="'settings.notifications.testRow' | transloco"
        [hint]="'settings.notifications.testHint' | transloco"
      >
        <button
          type="button"
          appButton="secondary"
          size="sm"
          [busy]="testing()"
          [disabled]="!settings().notificationsEnabled"
          (click)="test()"
        >
          <app-icon [path]="bell" />
          {{ 'settings.notifications.test' | transloco }}
        </button>
      </app-setting-row>
    </app-panel>
  `,
})
export class NotificationsPanel {
  private readonly session = inject(SessionStore);
  private readonly toasts = inject(Toasts);
  private readonly translator = inject(Translator);
  protected readonly editor = inject(SettingsEditor);
  protected readonly bell = mdiBellRing;

  readonly settings = input.required<Settings>();
  protected readonly testing = signal(false);

  protected async test(): Promise<void> {
    this.testing.set(true);
    try {
      await this.session.sendTestNotification();
      this.toasts.success(this.translator.translate('settings.notifications.testSent'));
    } catch (error) {
      this.toasts.showError(error);
    } finally {
      this.testing.set(false);
    }
  }
}
