import { Component, computed, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiCommentMultiple, mdiEye, mdiThumbUp } from '@mdi/js';

import { PluralPipe } from '../../../core/i18n/plural.pipe';
import type { Video } from '../../../core/ipc/bindings/Video';
import type { VideoTotals } from '../../../core/ipc/bindings/VideoTotals';
import { StatTile } from '../../../shared/stat-tile/stat-tile';
import { VIDEO_COUNTERS } from '../counters';

/** Totals of several videos, and how many are missing from them. */
@Component({
  selector: 'app-video-totals',
  imports: [PluralPipe, StatTile, TranslocoPipe],
  template: `
    <div class="tiles">
      @for (tile of tiles(); track tile.counter) {
        <app-stat-tile
          [label]="'counters.' + tile.counter | transloco"
          [icon]="icons[tile.counter]"
          [value]="tile.total.value"
          [unknown]="'typed.never' | transloco"
        >
          @if (!missingTogether() && tile.total.unknown > 0) {
            <p class="missing">
              {{ tile.total.unknown | plural: 'units.videosWithoutThisNumber' }}
            </p>
          }
        </app-stat-tile>
      }
    </div>
    @if (missingTogether() && withoutFigures() > 0) {
      <p class="missing missing--all">
        {{ withoutFigures() | plural: 'units.videosWithoutFigures' }}
      </p>
    }
  `,
  styles: `
    @use '../../../../theme/mixins' as *;

    :host {
      display: block;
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

    .missing--all {
      margin-top: 8px;
    }
  `,
})
export class VideoTotalsView {
  protected readonly icons = {
    views: mdiEye,
    likes: mdiThumbUp,
    comments: mdiCommentMultiple,
  };

  /** From the core: a video of two mods must not count twice. */
  readonly totals = input.required<VideoTotals>();
  /** The same videos. */
  readonly videos = input.required<readonly Video[]>();

  protected readonly withoutFigures = computed(
    () =>
      this.videos().filter(({ figures }) =>
        VIDEO_COUNTERS.every((counter) => figures[counter] === null),
      ).length,
  );
  /** Said once when the same videos are missing everywhere, and for each number otherwise. */
  protected readonly missingTogether = computed(() =>
    VIDEO_COUNTERS.every((counter) => this.totals()[counter].unknown === this.withoutFigures()),
  );
  protected readonly tiles = computed(() =>
    VIDEO_COUNTERS.map((counter) => ({ counter, total: this.totals()[counter] })),
  );
}
