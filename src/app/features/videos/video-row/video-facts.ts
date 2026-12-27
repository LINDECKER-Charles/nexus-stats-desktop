import { Component, computed, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { LongDatePipe } from '../../../core/format/format.pipes';
import type { Video } from '../../../core/ipc/bindings/Video';
import { Icon } from '../../../shared/icon/icon';
import { PLATFORMS } from '../../../shared/platform/platforms';

/** Platform and day of a video, and who may see it when it is not everyone. */
@Component({
  selector: 'app-video-facts',
  imports: [Icon, LongDatePipe, TranslocoPipe],
  template: `
    <span class="platform">
      <app-icon [path]="platform().icon" />
      {{ platform().name }}
    </span>
    <span>{{ 'videos.publishedOn' | transloco: { date: video().publishedAt | longDate } }}</span>
    @if (video().visibility !== 'public') {
      <span class="nsd-pill">{{ 'videos.visibility.' + video().visibility | transloco }}</span>
    }
  `,
  styles: `
    @use '../../../../theme/mixins' as *;

    :host {
      display: flex;
      flex-wrap: wrap;
      gap: 2px 12px;
      color: var(--nsd-text-subdued);
      @include body-sm;
    }

    .platform {
      display: inline-flex;
      align-items: center;
      gap: 4px;
    }
  `,
})
export class VideoFacts {
  readonly video = input.required<Video>();

  protected readonly platform = computed(() => PLATFORMS[this.video().platform]);
}
