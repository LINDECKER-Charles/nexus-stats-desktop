import { Component, DestroyRef, inject, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import type { Video } from '../../core/ipc/bindings/Video';
import { VideoActions } from './video-actions';
import { VideoRow } from './video-row/video-row';

/** Followed videos, with what can be done to each. */
@Component({
  selector: 'app-video-list',
  imports: [TranslocoPipe, VideoRow],
  template: `
    <ul [attr.aria-label]="'nav.videos' | transloco">
      @for (video of videos(); track video.id) {
        <li>
          <app-video-row
            [video]="video"
            [onPageOf]="onPageOf()"
            (edited)="settle(actions.editMods(video))"
            (unfollowed)="settle(actions.unfollow(video))"
          />
        </li>
      }
    </ul>
  `,
  styles: `
    li + li {
      border-top: 1px solid var(--nsd-stroke-weak);
    }
  `,
})
export class VideoList {
  private readonly destroyRef = inject(DestroyRef);
  protected readonly actions = inject(VideoActions);

  readonly videos = input.required<readonly Video[]>();
  /** Uid of the mod whose page this is. */
  readonly onPageOf = input<string | null>(null);
  /** An action is over; tells whether it changed something. The row may be gone, with the focus. */
  readonly settled = output<boolean>();

  protected async settle(action: Promise<boolean>): Promise<void> {
    const changed = await action;
    // Gone when the profile changed meanwhile.
    if (!this.destroyRef.destroyed) {
      this.settled.emit(changed);
    }
  }
}
