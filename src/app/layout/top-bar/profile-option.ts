import { Component, computed, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiAlertCircle, mdiCheck } from '@mdi/js';

import { PluralPipe } from '../../core/i18n/plural.pipe';
import type { Profile } from '../../core/ipc/bindings/Profile';
import { Avatar } from '../../shared/avatar/avatar';
import { CountBadge } from '../../shared/count-badge/count-badge';
import { NexusStatus } from '../../shared/nexus-status/nexus-status';
import { Icon } from '../../shared/icon/icon';

/** A profile of the account menu: the one on screen is ticked, the others count what is unread. */
@Component({
  selector: 'app-profile-option',
  imports: [Avatar, CountBadge, Icon, NexusStatus, PluralPipe, TranslocoPipe],
  template: `
    <button
      type="button"
      class="nsd-dropdown__item"
      [attr.aria-current]="profile().active || null"
      (click)="chosen.emit()"
    >
      <app-avatar [src]="profile().account.avatarUrl" [size]="24" />
      <span class="identity">
        <span class="name" [title]="profile().account.name">{{ profile().account.name }}</span>
        <app-nexus-status [status]="profile().account.nexusStatus" />
      </span>
      @if (profile().active) {
        <app-icon class="active" [path]="icons.active" />
      } @else if (profile().unreadActivity === null) {
        <app-icon class="unreadable" [path]="icons.unreadable" />
        <span class="nsd-sr-only">, {{ 'errors.storage.title' | transloco }}</span>
      } @else if (unread() > 0) {
        <app-count-badge tone="accent" aria-hidden="true" [value]="unread()" [max]="99" />
        <span class="nsd-sr-only">, {{ unread() | plural: 'units.unread' }}</span>
      }
    </button>
  `,
  styles: `
    @use '../../../theme/mixins' as *;

    /* Takes the place of the 20 px icon of the other entries. */
    app-avatar {
      margin: -2px;
    }

    .identity {
      flex: 1;
      min-width: 0;
      text-align: start;
    }

    .name {
      overflow-wrap: anywhere;
      @include clamp(2);
    }

    [aria-current] .name {
      color: var(--nsd-text-strong);
      font-weight: 600;
    }

    .active {
      color: var(--nsd-primary);
    }

    .unreadable {
      color: var(--nsd-warning-subdued);
    }
  `,
})
export class ProfileOption {
  protected readonly icons = { active: mdiCheck, unreadable: mdiAlertCircle };

  readonly profile = input.required<Profile>();
  readonly chosen = output();
  protected readonly unread = computed(() => this.profile().unreadActivity ?? 0);
}
