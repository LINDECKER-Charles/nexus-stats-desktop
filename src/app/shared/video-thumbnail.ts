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
      <img
        alt=""
        loading="lazy"
        decoding="async"
        referrerpolicy="no-referrer"
        [src]="url"
        (error)="failed(url)"
      />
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

  protected readonly source = linkedSignal(() => this.video().thumbnailUrl);

  // The largest picture advertised for a YouTube video can return 404. Try its
  // conventional HQ variant once, only for a plain YouTube CDN path.
  protected failed(url: string): void {
    if (this.source() !== url) return;
    const videoId = /^https:\/\/i\.ytimg\.com\/vi\/([-_A-Za-z0-9]{11})\/[A-Za-z0-9_]+\.jpg$/.exec(
      url,
    )?.[1];
    const backup =
      this.video().platform === 'youtube' && videoId
        ? 'https://i.ytimg.com/vi/' + videoId + '/hqdefault.jpg'
        : null;
    this.source.set(backup === url ? null : backup);
  }

  protected readonly icon = computed(() => PLATFORMS[this.video().platform].icon);
}
