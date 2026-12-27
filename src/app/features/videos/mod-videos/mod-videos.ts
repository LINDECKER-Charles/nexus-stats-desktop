import { Component, computed, ElementRef, inject, input, viewChild } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiPlayBoxMultiple, mdiPlus } from '@mdi/js';

import type { Video } from '../../../core/ipc/bindings/Video';
import { ModVideosStore } from '../../../core/state/mod-videos.store';
import { ModsStore } from '../../../core/state/mods.store';
import { Button } from '../../../shared/button/button';
import { EmptyState } from '../../../shared/empty-state/empty-state';
import { ErrorState } from '../../../shared/error-state/error-state';
import { focusKeeper } from '../../../shared/focus/focus-keeper';
import { Icon } from '../../../shared/icon/icon';
import { Panel } from '../../../shared/panel/panel';
import { Skeleton } from '../../../shared/skeleton/skeleton';
import { VideoTotalsView } from '../totals/video-totals';
import { VideoActions } from '../video-actions';
import { VideoRow } from '../video-row/video-row';
import { VideoReadings } from './video-readings';

/** Videos about a mod, which its page loads along with the rest. */
@Component({
  selector: 'app-mod-videos',
  imports: [
    Button,
    EmptyState,
    ErrorState,
    Icon,
    Panel,
    Skeleton,
    TranslocoPipe,
    VideoReadings,
    VideoRow,
    VideoTotalsView,
  ],
  template: `
    <app-panel [heading]="'nav.videos' | transloco">
      <button #attach panelActions type="button" appButton="secondary" size="sm" (click)="add()">
        <app-icon [path]="icons.add" />
        {{ 'videos.attach' | transloco }}
      </button>
      @if (store.data(); as found) {
        @if (found.videos.length > 0) {
          <app-video-totals [totals]="found.totals" [videos]="videos()" />
          <ul class="list" [attr.aria-label]="'nav.videos' | transloco">
            @for (entry of found.videos; track entry.video.id) {
              <li class="video">
                <app-video-row
                  [video]="entry.video"
                  [publicMods]="mods.uids()"
                  [onPageOf]="modUid()"
                  (edited)="edit(entry.video)"
                />
                <app-video-readings [history]="entry" />
              </li>
            }
          </ul>
        } @else {
          <app-empty-state
            compact
            [icon]="icons.video"
            [heading]="'empty.modVideos.title' | transloco"
            [message]="'empty.modVideos.message' | transloco"
          />
        }
      } @else if (store.error(); as error) {
        <app-error-state compact [error]="error" (retry)="store.load(modUid())" />
      } @else {
        <app-skeleton height="96px" />
      }
    </app-panel>
  `,
  styles: `
    .list {
      margin-top: 12px;
    }

    .video + .video {
      border-top: 1px solid var(--nsd-stroke-weak);
    }
  `,
})
export class ModVideosPanel {
  private readonly actions = inject(VideoActions);
  private readonly attachButton = viewChild<unknown, ElementRef<HTMLElement>>('attach', {
    read: ElementRef,
  });
  private readonly keepFocus = focusKeeper(() => this.attachButton()?.nativeElement);
  protected readonly store = inject(ModVideosStore);
  protected readonly mods = inject(ModsStore);
  protected readonly icons = { add: mdiPlus, video: mdiPlayBoxMultiple };

  readonly modUid = input.required<string>();

  protected readonly videos = computed(
    () => this.store.data()?.videos.map((entry) => entry.video) ?? [],
  );

  protected add(): Promise<void> {
    return this.settle(this.actions.add(this.modUid()));
  }

  protected edit(video: Video): Promise<void> {
    return this.settle(this.actions.edit(video));
  }

  private async settle(action: Promise<boolean>): Promise<void> {
    if (await action) {
      await this.store.refresh();
    }
    this.keepFocus();
  }
}
