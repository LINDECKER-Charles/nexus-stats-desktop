import { Component, computed, inject, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { Translator } from '../../core/i18n/translator';
import type { Settings } from '../../core/ipc/bindings/Settings';
import { SyncStore } from '../../core/state/sync.store';
import { Panel } from '../../shared/panel/panel';
import { RelativeTime } from '../../shared/relative-time/relative-time';
import { SelectMenu, type SelectOption } from '../../shared/select-menu/select-menu';
import { SettingRow } from './setting-row';
import { SettingsEditor } from './settings-editor';
import { durationOf, syncIntervals } from './sync-intervals';

@Component({
  selector: 'app-sync-panel',
  imports: [Panel, RelativeTime, SelectMenu, SettingRow, TranslocoPipe],
  template: `
    <app-panel [heading]="'settings.sync.title' | transloco">
      <app-setting-row
        [label]="'settings.sync.interval' | transloco"
        [hint]="'settings.sync.intervalHint' | transloco"
      >
        <app-select-menu
          class="control"
          appearance="field"
          [label]="'settings.sync.interval' | transloco"
          [options]="options()"
          [value]="settings().syncIntervalMinutes"
          (valueChange)="editor.save({ syncIntervalMinutes: $event })"
        />
      </app-setting-row>
      <app-setting-row [label]="'settings.sync.last' | transloco">
        @if (sync.running()) {
          <span>{{ 'sync.running' | transloco }}</span>
        } @else if (sync.lastSuccessAt(); as last) {
          <app-relative-time [value]="last" />
        } @else {
          <span>{{ 'common.never' | transloco }}</span>
        }
      </app-setting-row>
      @if (sync.nextSyncAt(); as next) {
        <app-setting-row [label]="'settings.sync.next' | transloco">
          <app-relative-time [value]="next" />
        </app-setting-row>
      }
    </app-panel>
  `,
  styleUrl: './control.scss',
})
export class SyncPanel {
  private readonly translator = inject(Translator);
  protected readonly editor = inject(SettingsEditor);
  protected readonly sync = inject(SyncStore);

  readonly settings = input.required<Settings>();

  protected readonly options = computed<SelectOption<number>[]>(() =>
    syncIntervals(this.settings().syncIntervalMinutes).map((value) => {
      const { unit, count } = durationOf(value);
      return { value, label: this.translator.plural(unit, count) };
    }),
  );
}
