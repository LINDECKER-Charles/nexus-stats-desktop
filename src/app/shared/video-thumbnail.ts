import { Component, computed, input, linkedSignal } from '@angular/core';

import type { Video } from '../core/ipc/bindings/Video';
import { Icon } from './icon/icon';
import { PLATFORMS } from './platform/platforms';

/** 16:9 picture, or the icon of the platform when there is none. Decorative, beside the title. */
@Component({
  selector: 'app-video-thumbnail',
  imports: [Icon],
  host: { '[class.fallback]': '!source()' },
  template: `
    @if (source(); as url) {
      <img alt="" loading="lazy" decoding="async" [src]="url" (error)="failed.set(true)" />
    } @else {
      <app-icon [path]="icon()" [size]="24" />
    }
  `,
  styles: `
    :host {
      display: flex;
      align-items: center;
      justify-content: center;
      aspect-ratio: 16 / 9;
      overflow: hidden;
      border-radius: var(--nsd-radius-xs);
      background: var(--nsd-surface-translucent-low);
      color: var(--nsd-text-moderate);
    }

    img {
      width: 100%;
      height: 100%;
      object-fit: cover;
    }
  `,
})
export class VideoThumbnail {
  readonly video = input.required<Pick<Video, 'platform' | 'thumbnailUrl'>>();

  protected readonly failed = linkedSignal({
    source: () => this.video().thumbnailUrl,
    computation: () => false,
  });
  protected readonly source = computed(() => (this.failed() ? null : this.video().thumbnailUrl));
  protected readonly icon = computed(() => PLATFORMS[this.video().platform].icon);
}
