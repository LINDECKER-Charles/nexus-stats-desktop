import { Component, ElementRef, inject, input, viewChild } from '@angular/core';
import { RouterLink } from '@angular/router';
import { IonRouterLinkWithHref } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiPlayBoxMultiple, mdiPlus } from '@mdi/js';

import { ModVideosStore } from '../../../core/state/mod-videos.store';
import { Button } from '../../../shared/button/button';
import { EmptyState } from '../../../shared/empty-state/empty-state';
import { ErrorState } from '../../../shared/error-state/error-state';
import { focusKeeper } from '../../../shared/focus/focus-keeper';
import { Icon } from '../../../shared/icon/icon';
import { Panel } from '../../../shared/panel/panel';
import { YoutubeLinks } from '../../platforms/youtube-links';
import { VideoTotals } from '../totals/video-totals';
import { VideoList } from '../video-list';
import { VideoListSkeleton } from '../video-list-skeleton';

/** Videos about a mod, which its page loads along with the rest. */
@Component({
  selector: 'app-mod-videos',
  imports: [
    Button,
    EmptyState,
    ErrorState,
    Icon,
    IonRouterLinkWithHref,
    Panel,
    RouterLink,
    TranslocoPipe,
    VideoList,
    VideoListSkeleton,
    VideoTotals,
    YoutubeLinks,
  ],
  template: `
    @if (store.data(); as found) {
      <app-video-totals [totals]="found.totals" />
      <app-panel [heading]="'nav.videos' | transloco">
        <a #adder panelActions appButton="secondary" size="sm" routerLink="/videos/add">
          <app-icon [path]="icons.add" />
          {{ 'videos.add' | transloco }}
        </a>
        @if (found.videos.length > 0) {
          <app-video-list
            [videos]="found.videos"
            [onPageOf]="modUid()"
            (settled)="settle($event)"
          />
        } @else {
          <app-empty-state
            compact
            [icon]="icons.video"
            [heading]="'empty.modVideos.title' | transloco"
            [message]="'empty.modVideos.message' | transloco"
          />
        }
      </app-panel>
      @if (found.videos.length > 0) {
        <app-youtube-links />
      }
    } @else if (store.error(); as error) {
      <app-error-state [error]="error" (retry)="store.load(modUid())" />
    } @else {
      <app-video-list-skeleton />
    }
  `,
  styles: `
    :host {
      display: grid;
      grid-template-columns: minmax(0, 1fr);
      gap: 24px;
    }

    app-video-totals:empty {
      display: none;
    }
  `,
})
export class ModVideosPanel {
  private readonly adder = viewChild<unknown, ElementRef<HTMLElement>>('adder', {
    read: ElementRef,
  });
  private readonly keepFocus = focusKeeper(() => this.adder()?.nativeElement);
  protected readonly store = inject(ModVideosStore);
  protected readonly icons = { add: mdiPlus, video: mdiPlayBoxMultiple };

  readonly modUid = input.required<string>();

  protected async settle(changed: boolean): Promise<void> {
    if (changed) {
      await this.store.refresh();
    }
    this.keepFocus();
  }
}
