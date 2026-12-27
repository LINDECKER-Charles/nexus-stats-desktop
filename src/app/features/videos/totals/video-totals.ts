import { Component, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { PluralPipe } from '../../../core/i18n/plural.pipe';
import type { PlatformTotals } from '../../../core/ipc/bindings/PlatformTotals';
import { Icon } from '../../../shared/icon/icon';
import { PLATFORMS } from '../../../shared/platform/platforms';
import { StatTile } from '../../../shared/stat-tile/stat-tile';
import { COUNTER_ICONS, VIDEO_COUNTERS } from '../video-counters';

/**
 * Totals of each platform, never added together, and how many videos are missing from them. A
 * single one is not named: there is nothing to tell apart.
 */
@Component({
  selector: 'app-video-totals',
  imports: [Icon, PluralPipe, StatTile, TranslocoPipe],
  template: `
    @for (entry of totals(); track entry.platform) {
      @let platform = platforms[entry.platform];
      <section [attr.aria-label]="'videos.totalsOf' | transloco: { platform: platform.name }">
        @if (totals().length > 1) {
          <h2 class="heading nsd-body-md nsd-semibold nsd-strong">
            <app-icon [path]="platform.icon" [size]="20" />
            {{ platform.name }}
            <span class="nsd-subdued count">{{ entry.videos | plural: 'units.videos' }}</span>
          </h2>
        }
        <div class="tiles">
          @for (counter of counters; track counter) {
            <app-stat-tile
              [label]="'counters.' + counter | transloco"
              [icon]="icons[counter]"
              [value]="entry[counter].value"
              [unknown]="'videos.unknownTotal' | transloco"
            >
              @if (entry[counter].unknown > 0) {
                <p class="missing">
                  {{ entry[counter].unknown | plural: 'units.videosWithoutThisNumber' }}
                </p>
              }
            </app-stat-tile>
          }
        </div>
      </section>
    }
  `,
  styles: `
    @use '../../../../theme/mixins' as *;

    :host {
      display: grid;
      gap: 20px;
    }

    .heading {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 4px 8px;
      margin-bottom: 8px;
    }

    .count {
      font-weight: 400;
    }

    .tiles {
      display: grid;
      grid-template-columns: repeat(3, minmax(0, 1fr));
      gap: 8px;

      // Room for the longest label, in French too.
      @include mobile {
        grid-template-columns: repeat(2, minmax(0, 1fr)) minmax(116px, 1fr);

        app-stat-tile {
          padding-inline: 10px;
        }
      }
    }

    .missing {
      color: var(--nsd-text-subdued);
      @include body-sm;
    }
  `,
})
export class VideoTotals {
  protected readonly platforms = PLATFORMS;
  protected readonly counters = VIDEO_COUNTERS;
  protected readonly icons = COUNTER_ICONS;

  /** From the core: a video of two mods must not count twice. */
  readonly totals = input.required<readonly PlatformTotals[]>();
}
