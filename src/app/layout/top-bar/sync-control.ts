import { Component, computed, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiRefresh } from '@mdi/js';

import { Clock } from '../../core/format/clock';
import { Formatter } from '../../core/format/formatter';
import { Translator } from '../../core/i18n/translator';
import type { SyncReport } from '../../core/ipc/bindings/SyncReport';
import { ActiveProfile } from '../../core/state/active-profile';
import { SyncStore } from '../../core/state/sync.store';
import { Button } from '../../shared/button/button';
import { Icon } from '../../shared/icon/icon';
import { Toasts } from '../../shared/toast/toasts';
import { Tooltip } from '../../shared/tooltip/tooltip';

const MINUTE_MS = 60_000;

/** Age of the data, state of the synchronisation, and the button starting one. */
@Component({
  selector: 'app-sync-control',
  imports: [Button, Icon, Tooltip, TranslocoPipe],
  template: `
    <span class="state" [appTooltip]="next()" tooltipSide="bottom">
      <span [class]="'state__dot state__dot--' + tone()"></span>
      {{ text() }}
    </span>
    <button
      type="button"
      appButton="tertiary"
      shape="round"
      tooltipSide="bottom"
      [busy]="sync.running()"
      [attr.aria-label]="'sync.now' | transloco"
      [appTooltip]="'sync.now' | transloco"
      (click)="synchronise()"
    >
      <app-icon [path]="refreshIcon" />
    </button>
  `,
  styleUrl: './sync-control.scss',
})
export class SyncControl {
  protected readonly sync = inject(SyncStore);
  private readonly profile = inject(ActiveProfile);
  private readonly clock = inject(Clock);
  private readonly formatter = inject(Formatter);
  private readonly translator = inject(Translator);
  private readonly toasts = inject(Toasts);
  protected readonly refreshIcon = mdiRefresh;

  protected readonly tone = computed(() => {
    if (this.sync.running()) {
      return 'busy';
    }
    if (this.sync.lastError()) {
      return 'failed';
    }
    return this.sync.lastSuccessAt() ? 'fresh' : 'never';
  });
  protected readonly text = computed(() => {
    const last = this.sync.lastSuccessAt();
    if (this.sync.running()) {
      return this.translator.translate('sync.running');
    }
    if (last === null) {
      return this.translator.translate('sync.neverSynced');
    }
    return this.clock.now() - Date.parse(last) < MINUTE_MS
      ? this.translator.translate('sync.justNow')
      : this.translator.translate('sync.lastSuccess', { time: this.formatter.relative(last) });
  });
  protected readonly next = computed(() => {
    const next = this.sync.nextSyncAt();
    return next === null || Date.parse(next) <= this.clock.now()
      ? ''
      : this.translator.translate('sync.next', { time: this.formatter.relative(next) });
  });

  protected async synchronise(): Promise<void> {
    const memberId = this.profile.memberId();
    // Figures of a profile that was left would be read as those of the one on screen.
    const isStillShown = () => memberId === this.profile.memberId();
    try {
      const report = await this.sync.syncNow();
      if (isStillShown()) {
        this.toasts.success(this.describe(report));
      }
    } catch (error) {
      if (isStillShown()) {
        this.toasts.showError(error);
      }
    }
  }

  private describe(report: SyncReport): string {
    const changes = [
      { key: 'units.newDownloads', count: report.downloadsGained },
      { key: 'units.newEndorsements', count: report.newEndorsements },
      { key: 'units.newMods', count: report.newMods },
      { key: 'units.alertsTriggered', count: report.alertsTriggered },
    ] as const;
    const sentences = changes
      .filter(({ count }) => count > 0)
      .map(({ key, count }) => this.translator.plural(key, count));
    return sentences.length > 0 ? sentences.join(', ') : this.translator.translate('sync.noChange');
  }
}
