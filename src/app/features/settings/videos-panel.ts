import { Component, inject, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import type { Settings } from '../../core/ipc/bindings/Settings';
import { Panel } from '../../shared/panel/panel';
import { Switch } from '../../shared/switch/switch';
import { SettingRow } from './setting-row';
import { SettingsEditor } from './settings-editor';

/** Which videos of the channels are read, for every profile. */
@Component({
  selector: 'app-videos-panel',
  imports: [Panel, SettingRow, Switch, TranslocoPipe],
  template: `
    <app-panel [heading]="'settings.videos.title' | transloco">
      <app-setting-row
        [label]="'settings.videos.unlisted' | transloco"
        [hint]="'settings.videos.unlistedHint' | transloco"
      >
        <app-switch
          [checked]="settings().followUnlistedVideos"
          [label]="'settings.videos.unlisted' | transloco"
          (toggled)="editor.save({ followUnlistedVideos: $event })"
        />
      </app-setting-row>
    </app-panel>
  `,
})
export class VideosPanel {
  protected readonly editor = inject(SettingsEditor);

  readonly settings = input.required<Settings>();
}
