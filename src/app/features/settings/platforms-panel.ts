import { Component, computed, ElementRef, inject, viewChild } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import type { Channel } from '../../core/ipc/bindings/Channel';
import type { PlatformAccess } from '../../core/ipc/bindings/PlatformAccess';
import { PlatformsStore } from '../../core/state/platforms.store';
import { SessionStore } from '../../core/state/session.store';
import { VideosStore } from '../../core/state/videos.store';
import { ErrorState } from '../../shared/error-state/error-state';
import { focusKeeper } from '../../shared/focus/focus-keeper';
import { Panel } from '../../shared/panel/panel';
import { Skeleton } from '../../shared/skeleton/skeleton';
import { connectable } from '../platforms/guides';
import { PlatformConnection } from '../platforms/platform-connection';
import { YoutubeLinks } from '../platforms/youtube-links';
import { PlatformRow } from './platform-row';

/** Channels of the profile on screen: which are connected, and how to connect the others. */
@Component({
  selector: 'app-platforms-panel',
  imports: [ErrorState, Panel, PlatformRow, Skeleton, TranslocoPipe, YoutubeLinks],
  template: `
    <app-panel [heading]="'settings.platforms.title' | transloco">
      <p #intro class="intro nsd-body-sm nsd-subdued" tabindex="-1">
        {{ 'settings.platforms.intro' | transloco: { name: session.account()?.name ?? '' } }}
      </p>
      @if (rows(); as found) {
        <ul>
          @for (row of found; track row.access.platform) {
            <li>
              <app-platform-row
                [access]="row.access"
                [channel]="row.channel"
                [disconnecting]="connection.isDisconnecting(row.access.platform)"
                (connected)="connect(row.access, row.channel)"
                (disconnected)="disconnect($event)"
              />
            </li>
          }
        </ul>
        <app-youtube-links />
      } @else if (error(); as code) {
        <app-error-state compact [error]="code" (retry)="load()" />
      } @else {
        <div aria-busy="true">
          <span class="nsd-sr-only">{{ 'common.loading' | transloco }}</span>
          <app-skeleton height="56px" />
        </div>
      }
    </app-panel>
  `,
  styles: `
    .intro {
      margin-bottom: 4px;
    }

    li {
      padding: 12px 0;
      border-bottom: 1px solid var(--nsd-stroke-weak);
    }

    app-youtube-links {
      display: block;
      margin-top: 12px;
    }
  `,
})
export class PlatformsPanel {
  private readonly platforms = inject(PlatformsStore);
  private readonly videos = inject(VideosStore);
  private readonly intro = viewChild<unknown, ElementRef<HTMLElement>>('intro', {
    read: ElementRef,
  });
  private readonly keepFocus = focusKeeper(() => this.intro()?.nativeElement);
  protected readonly connection = inject(PlatformConnection);
  protected readonly session = inject(SessionStore);

  /** `null` as long as both are not known. */
  protected readonly rows = computed(() => {
    const accesses = this.platforms.data();
    const channels = this.videos.data()?.channels;
    return accesses && channels
      ? connectable(accesses).map((access) => ({
          access,
          channel: channels.find(({ platform }) => platform === access.platform) ?? null,
        }))
      : null;
  });
  protected readonly error = computed(() => this.platforms.error() ?? this.videos.error());

  constructor() {
    this.load();
  }

  protected load(): void {
    void this.platforms.load();
    void this.videos.load();
  }

  protected async connect(access: PlatformAccess, channel: Channel | null): Promise<void> {
    await this.connection.connect(access, channel);
    this.keepFocus();
  }

  /** The button goes with the channel. */
  protected async disconnect(channel: Channel): Promise<void> {
    await this.connection.disconnect(channel);
    this.keepFocus();
  }
}
