import { Component, computed, inject, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { Translator } from '../../core/i18n/translator';
import type { LanguagePreference } from '../../core/ipc/bindings/LanguagePreference';
import type { Settings } from '../../core/ipc/bindings/Settings';
import { Panel } from '../../shared/panel/panel';
import { SelectMenu, type SelectOption } from '../../shared/select-menu/select-menu';
import { SettingRow } from './setting-row';
import { SettingsEditor } from './settings-editor';

const LANGUAGES: readonly LanguagePreference[] = ['system', 'en', 'fr'];

@Component({
  selector: 'app-language-panel',
  imports: [Panel, SelectMenu, SettingRow, TranslocoPipe],
  template: `
    <app-panel [heading]="'settings.language.title' | transloco">
      <app-setting-row
        [label]="'settings.language.label' | transloco"
        [hint]="'settings.language.hint' | transloco"
      >
        <app-select-menu
          class="control"
          appearance="field"
          [label]="'settings.language.label' | transloco"
          [options]="options()"
          [value]="settings().language"
          (valueChange)="editor.save({ language: $event })"
        />
      </app-setting-row>
    </app-panel>
  `,
  styleUrl: './control.scss',
})
export class LanguagePanel {
  private readonly translator = inject(Translator);
  protected readonly editor = inject(SettingsEditor);

  readonly settings = input.required<Settings>();

  protected readonly options = computed<SelectOption<LanguagePreference>[]>(() =>
    LANGUAGES.map((value) => ({
      value,
      label: this.translator.translate(`settings.language.${value}`),
    })),
  );
}
