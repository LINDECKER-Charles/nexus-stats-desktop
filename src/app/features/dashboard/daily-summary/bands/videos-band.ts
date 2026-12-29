import { Component, computed, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiChevronDown, mdiEye, mdiPlayBoxMultiple } from '@mdi/js';

import { FullNumberPipe } from '../../../../core/format/format.pipes';
import { PluralPipe } from '../../../../core/i18n/plural.pipe';
import type { TranslationKey } from '../../../../core/i18n/translation-key';
import type { PlatformDay } from '../../../../core/ipc/bindings/PlatformDay';
import { Icon } from '../../../../shared/icon/icon';
import { PLATFORMS } from '../../../../shared/platform/platforms';
import { UnknownValue } from '../../../../shared/unknown-value/unknown-value';
import { platformBand } from './platform-band';
import { SummaryBandView } from './summary-band';

/** The views of one platform, on the folded line. */
interface Views {
  readonly platform: PlatformDay['platform'];
  readonly name: string;
  readonly icon: string;
  /** `0` when no video is followed there. */
  readonly videos: number;
  readonly value: number | null;
  readonly unknown: TranslationKey;
}

/**
 * Every platform on one folded line, their views side by side; unfolded, the band of each. Views of
 * two platforms are never added together: the terms of YouTube forbid it.
 */
@Component({
  selector: 'app-videos-band',
  imports: [FullNumberPipe, Icon, PluralPipe, SummaryBandView, TranslocoPipe, UnknownValue],
  template: `
    <details class="fold">
      <summary class="fold__line">
        <span class="fold__icon"><app-icon [path]="icons.videos" [size]="20" /></span>
        <h3 class="fold__name">{{ 'summary.videoHistory' | transloco }}</h3>
        <span class="views">
          @for (item of views(); track item.platform) {
            <span class="view">
              <app-icon class="view__brand" [path]="item.icon" />
              <span class="view__name">{{ item.name }}</span>
              <!-- Spaced, so that a screen reader does not run the words together. -->
              @if (item.videos === 0) {
                <span class="view__none"> {{ 0 | plural: 'units.followedVideos' }}</span>
              } @else {
                <app-icon class="view__unit" [path]="icons.views" />
                <span class="nsd-sr-only"> {{ 'counters.views' | transloco }} </span>
                <span class="view__value">
                  @if (item.value === null) {
                    <app-unknown-value [reason]="item.unknown | transloco" />
                  } @else {
                    {{ item.value | fullNumber }}
                  }
                </span>
              }
            </span>
          }
        </span>
        <app-icon class="fold__chevron" [path]="icons.expand" [size]="20" />
      </summary>
      <div class="fold__bands">
        @for (band of bands(); track band.id) {
          <app-summary-band [band]="band" />
        }
      </div>
    </details>
  `,
  styleUrl: './videos-band.scss',
})
export class VideosBand {
  protected readonly icons = { videos: mdiPlayBoxMultiple, views: mdiEye, expand: mdiChevronDown };

  readonly platforms = input.required<readonly PlatformDay[]>();
  readonly day = input.required<string>();

  protected readonly views = computed(() => this.platforms().map(viewsOf));
  protected readonly bands = computed(() =>
    this.platforms().map((figures) => platformBand(figures, this.day())),
  );
}

function viewsOf({ platform, videos, readOn, views }: PlatformDay): Views {
  const { name, icon } = PLATFORMS[platform];
  return {
    platform,
    name,
    icon,
    videos,
    value: readOn === null ? null : views.total.value,
    unknown: readOn === null ? 'summary.videosNotRead' : 'videos.unknownTotal',
  };
}
