import { Component, computed, inject, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiAlert } from '@mdi/js';

import { LongDatePipe } from '../../../core/format/format.pipes';
import type { Channel } from '../../../core/ipc/bindings/Channel';
import type { PlatformAccess } from '../../../core/ipc/bindings/PlatformAccess';
import { PlatformsStore } from '../../../core/state/platforms.store';
import { Button } from '../../../shared/button/button';
import { Icon } from '../../../shared/icon/icon';
import { PLATFORMS } from '../../../shared/platform/platforms';
import { connectable } from '../../platforms/guides';

/** What goes wrong with the channels: an access that was lost, a reading that failed. */
@Component({
  selector: 'app-channel-notices',
  imports: [Button, Icon, LongDatePipe, TranslocoPipe],
  template: `
    @for (channel of troubled(); track channel.platform) {
      @let platform = platforms[channel.platform].name;
      <div class="notice">
        <app-icon class="icon" [path]="icon" [size]="20" />
        @if (channel.erasedOn; as day) {
          <p class="text">
            {{
              'videos.notices.accessLost'
                | transloco: { platform, name: channel.name, date: day | longDate }
            }}
          </p>
          @if (accessTo(channel); as access) {
            <button
              type="button"
              appButton="primary"
              size="sm"
              [attr.aria-label]="'connect.againNamed' | transloco: { platform }"
              (click)="renewed.emit({ access, channel })"
            >
              {{ 'connect.again' | transloco }}
            </button>
          }
        } @else if (channel.lastError; as error) {
          <p class="text">
            {{ 'videos.notices.readFailed' | transloco: { platform, name: channel.name } }}
            {{ 'errors.' + error.code + '.message' | transloco }}
          </p>
        }
      </div>
    }
  `,
  styles: `
    :host {
      display: grid;
      gap: 8px;
    }

    :host(:not(:has(.notice))) {
      display: none;
    }

    .notice {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 8px 12px;
      padding: 12px 16px;
      border-radius: var(--nsd-radius-sm);
      background: var(--nsd-warning-bg);
    }

    .icon {
      color: var(--nsd-warning-strong);
    }

    .text {
      flex: 1 1 240px;
      min-width: 0;
      color: var(--nsd-text-strong);
      overflow-wrap: anywhere;
    }
  `,
})
export class ChannelNotices {
  private readonly accesses = inject(PlatformsStore).data;
  protected readonly platforms = PLATFORMS;
  protected readonly icon = mdiAlert;

  readonly channels = input.required<readonly Channel[]>();
  /** Left to the page, which stays when the notice goes. */
  readonly renewed = output<{ access: PlatformAccess; channel: Channel }>();

  protected readonly troubled = computed(() =>
    this.channels().filter(({ erasedOn, lastError }) => erasedOn !== null || lastError !== null),
  );

  protected accessTo({ platform }: Channel) {
    return connectable(this.accesses() ?? []).find((access) => access.platform === platform);
  }
}
