import { Component, computed, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiAlertOctagon, mdiWifiOff } from '@mdi/js';

import type { TranslationKey } from '../../core/i18n/translation-key';
import { SyncStore } from '../../core/state/sync.store';
import { Icon } from '../../shared/icon/icon';

/** Says that the latest synchronisation failed while saved data stays on screen. */
@Component({
  selector: 'app-sync-banner',
  imports: [Icon, TranslocoPipe],
  template: `
    @if (error(); as failure) {
      <p class="banner">
        <app-icon class="banner__icon" [path]="failure.icon" />
        <span>
          <strong class="banner__title">{{ failure.title | transloco }}</strong>
          {{ failure.message | transloco }} {{ 'sync.stale' | transloco }}
        </span>
      </p>
    }
  `,
  styles: `
    .banner {
      display: flex;
      align-items: flex-start;
      gap: 8px;
      padding: 10px var(--nsd-content-gutter);
      border-bottom: 1px solid var(--nsd-stroke-weak);
      background: var(--nsd-surface-low);
      color: var(--nsd-text-moderate);
      font-size: 12px;
      line-height: 16px;
      letter-spacing: 0.025em;
    }

    .banner__icon {
      color: var(--nsd-warning-subdued);
    }

    .banner__title {
      margin-right: 4px;
      color: var(--nsd-text-strong);
      font-weight: 600;
    }
  `,
  host: { role: 'status' },
})
export class SyncBanner {
  private readonly sync = inject(SyncStore);

  protected readonly error = computed(() => {
    const code = this.sync.lastError()?.code;
    if (!code || code === 'syncInProgress') {
      return null;
    }
    const title: TranslationKey = `errors.${code}.title`;
    const message: TranslationKey = `errors.${code}.message`;
    return { title, message, icon: code === 'network' ? mdiWifiOff : mdiAlertOctagon };
  });
}
