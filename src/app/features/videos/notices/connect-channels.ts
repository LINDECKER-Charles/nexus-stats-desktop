import { Component, computed, inject, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiPlayBoxMultiple } from '@mdi/js';

import type { PlatformAccess } from '../../../core/ipc/bindings/PlatformAccess';
import { PlatformsStore } from '../../../core/state/platforms.store';
import { Button } from '../../../shared/button/button';
import { EmptyState } from '../../../shared/empty-state/empty-state';
import { Icon } from '../../../shared/icon/icon';
import { Panel } from '../../../shared/panel/panel';
import { PLATFORMS } from '../../../shared/platform/platforms';
import { connectable } from '../../platforms/guides';
import { YoutubeLinks } from '../../platforms/youtube-links';

/** Before any channel: what following videos does, and how to start. */
@Component({
  selector: 'app-connect-channels',
  imports: [Button, EmptyState, Icon, Panel, TranslocoPipe, YoutubeLinks],
  template: `
    <app-panel>
      <app-empty-state
        [icon]="icon"
        [heading]="'empty.channels.title' | transloco"
        [message]="'empty.channels.message' | transloco"
      >
        <div class="choices">
          @for (access of accesses(); track access.platform; let first = $first) {
            @let platform = platforms[access.platform];
            <button
              type="button"
              [appButton]="first ? 'primary' : 'secondary'"
              (click)="chosen.emit(access)"
            >
              <app-icon [path]="platform.icon" />
              {{ 'connect.title' | transloco: { platform: platform.name } }}
            </button>
          }
        </div>
        <app-youtube-links />
      </app-empty-state>
    </app-panel>
  `,
  styles: `
    .choices {
      display: flex;
      flex-wrap: wrap;
      justify-content: center;
      gap: 8px;
    }
  `,
})
export class ConnectChannels {
  private readonly store = inject(PlatformsStore);
  protected readonly platforms = PLATFORMS;
  protected readonly icon = mdiPlayBoxMultiple;

  /** Left to the page, which stays when this gives way to the videos. */
  readonly chosen = output<PlatformAccess>();

  protected readonly accesses = computed(() => connectable(this.store.data() ?? []));
}
