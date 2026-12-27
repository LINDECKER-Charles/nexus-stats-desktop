import { Component, computed, inject, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import {
  mdiChartLine,
  mdiDelete,
  mdiFlagCheckered,
  mdiPencil,
  mdiPlayBoxMultiple,
  mdiThumbUp,
  mdiTrophy,
} from '@mdi/js';

import { Translator } from '../../core/i18n/translator';
import type { AlertRule } from '../../core/ipc/bindings/AlertRule';
import { Button } from '../../shared/button/button';
import { Icon } from '../../shared/icon/icon';
import { ModThumbnail } from '../../shared/mod-thumbnail/mod-thumbnail';
import { Switch } from '../../shared/switch/switch';
import { Tooltip } from '../../shared/tooltip/tooltip';
import { type AlertType, subjectOf } from './alert-form';
import { ruleSentence } from './rule-sentence';

const TYPE_ICONS: Record<AlertType, string> = {
  newEndorsement: mdiThumbUp,
  dailyGain: mdiChartLine,
  totalReached: mdiFlagCheckered,
  milestone: mdiTrophy,
  videoActivity: mdiPlayBoxMultiple,
  videoTotalReached: mdiFlagCheckered,
  videoMilestone: mdiTrophy,
};

@Component({
  selector: 'app-alert-rule-row',
  imports: [Button, Icon, ModThumbnail, Switch, Tooltip, TranslocoPipe],
  templateUrl: './alert-rule-row.html',
  styleUrl: './alert-rule-row.scss',
  host: { '[class.is-off]': '!enabled()' },
})
export class AlertRuleRow {
  private readonly translator = inject(Translator);
  protected readonly icons = { edit: mdiPencil, remove: mdiDelete };

  readonly rule = input.required<AlertRule>();
  /** Shown state: ahead of `rule` while a change is being saved. */
  readonly enabled = input.required<boolean>();
  readonly toggled = output<boolean>();
  readonly edited = output();
  readonly removed = output();

  protected readonly icon = computed(() => TYPE_ICONS[this.rule().trigger.type]);
  protected readonly scope = computed(() => {
    const { trigger, mod } = this.rule();
    if (subjectOf(trigger.type) === 'mods') {
      return mod?.gameName ?? this.translator.translate('alerts.allMods');
    }
    return mod
      ? this.translator.translate('alerts.videosAbout', { mod: mod.name })
      : this.translator.translate('alerts.allVideos');
  });
  protected readonly sentence = computed(() => {
    const { trigger, mod } = this.rule();
    return ruleSentence(this.translator, trigger, mod?.name ?? null);
  });
}
