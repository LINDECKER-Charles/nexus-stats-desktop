import { Component, inject, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import type { Settings } from '../../core/ipc/bindings/Settings';
import { Panel } from '../../shared/panel/panel';
import { Switch } from '../../shared/switch/switch';
import { SettingRow } from './setting-row';
import { SettingsEditor } from './settings-editor';

/** Desktop only. */
@Component({
  selector: 'app-system-panel',
  imports: [Panel, SettingRow, Switch, TranslocoPipe],
  template: `
    <app-panel [heading]="'settings.system.title' | transloco">
      <app-setting-row
        [label]="'settings.system.launchAtStartup' | transloco"
        [hint]="'settings.system.launchAtStartupHint' | transloco"
      >
        <app-switch
          [checked]="settings().launchAtStartup"
          [label]="'settings.system.launchAtStartup' | transloco"
          (toggled)="editor.save({ launchAtStartup: $event })"
        />
      </app-setting-row>
      <app-setting-row
        [label]="'settings.system.closeToTray' | transloco"
        [hint]="'settings.system.closeToTrayHint' | transloco"
      >
        <app-switch
          [checked]="settings().closeToTray"
          [label]="'settings.system.closeToTray' | transloco"
          (toggled)="editor.save({ closeToTray: $event })"
        />
      </app-setting-row>
    </app-panel>
  `,
})
export class SystemPanel {
  protected readonly editor = inject(SettingsEditor);

  readonly settings = input.required<Settings>();
}
