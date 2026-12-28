import { Component, computed, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiCheck, mdiOpenInNew } from '@mdi/js';

import { PluralPipe } from '../../core/i18n/plural.pipe';
import type { Profile } from '../../core/ipc/bindings/Profile';
import { Avatar } from '../../shared/avatar/avatar';
import { Button } from '../../shared/button/button';
import { ExternalLink } from '../../shared/external-link/external-link';
import { Icon } from '../../shared/icon/icon';
import { NexusStatus } from '../../shared/nexus-status/nexus-status';

/** A followed account. Its buttons are named after it: the same ones are on every row. */
@Component({
  selector: 'app-profile-row',
  imports: [Avatar, Button, ExternalLink, Icon, NexusStatus, PluralPipe, TranslocoPipe],
  template: `
    <app-avatar [src]="account().avatarUrl" [size]="48" />
    <div class="text">
      <p class="name">{{ account().name }}</p>
      <app-nexus-status [status]="account().nexusStatus" />
      <p class="nsd-body-sm nsd-subdued">
        {{ account().publicModCount | plural: 'units.mods' }} ·
        {{ account().uniqueDownloads | plural: 'units.uniqueDownloads' }}
      </p>
    </div>
    <div class="actions">
      @if (alone()) {
        <!-- Nothing else could be shown. -->
      } @else if (profile().active) {
        <span class="shown nsd-body-sm">
          <app-icon [path]="icons.shown" [size]="16" />
          {{ 'settings.profiles.shown' | transloco }}
        </span>
      } @else {
        <button
          type="button"
          appButton="secondary"
          size="sm"
          [disabled]="removing()"
          [attr.aria-label]="'settings.profiles.showNamed' | transloco: { name: account().name }"
          (click)="shown.emit()"
        >
          {{ 'settings.profiles.show' | transloco }}
        </button>
      }
      <a
        appButton="secondary"
        size="sm"
        shape="icon"
        [appExternalLink]="account().profileUrl"
        [attr.aria-label]="'settings.profiles.viewProfile' | transloco: { name: account().name }"
      >
        <app-icon [path]="icons.external" />
      </a>
      <button
        type="button"
        appButton="danger"
        size="sm"
        [busy]="removing()"
        [attr.aria-label]="'settings.profiles.removeNamed' | transloco: { name: account().name }"
        (click)="removed.emit()"
      >
        {{ 'settings.profiles.remove' | transloco }}
      </button>
    </div>
  `,
  styles: `
    :host {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 12px;
    }

    .text {
      flex: 1 1 180px;
      min-width: 0;
    }

    .name {
      color: var(--nsd-text-strong);
      font-size: 16px;
      font-weight: 600;
      line-height: 24px;
      overflow-wrap: anywhere;
    }

    .actions {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 8px;
    }

    .shown {
      display: inline-flex;
      align-items: center;
      gap: 4px;
      padding: 0 8px;
      color: var(--nsd-text-strong);
    }
  `,
})
export class ProfileRow {
  protected readonly icons = { shown: mdiCheck, external: mdiOpenInNew };

  readonly profile = input.required<Profile>();
  /** The only one followed. */
  readonly alone = input(false);
  readonly removing = input(false);
  readonly shown = output();
  readonly removed = output();
  protected readonly account = computed(() => this.profile().account);
}
