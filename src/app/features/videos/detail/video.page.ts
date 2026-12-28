import {
  Component,
  computed,
  DestroyRef,
  ElementRef,
  inject,
  input,
  numberAttribute,
  viewChild,
} from '@angular/core';
import { RouterLink } from '@angular/router';
import { NavController, type ViewWillEnter } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiEyeOff, mdiOpenInNew, mdiPuzzleEdit } from '@mdi/js';

import type { Video } from '../../../core/ipc/bindings/Video';
import { ModsStore } from '../../../core/state/mods.store';
import { VideoHistoryStore } from '../../../core/state/video-history.store';
import { Button } from '../../../shared/button/button';
import { ErrorState } from '../../../shared/error-state/error-state';
import { ExternalLink } from '../../../shared/external-link/external-link';
import { focusKeeper } from '../../../shared/focus/focus-keeper';
import { Icon } from '../../../shared/icon/icon';
import { Page } from '../../../shared/page/page';
import { Panel } from '../../../shared/panel/panel';
import { PLATFORMS } from '../../../shared/platform/platforms';
import { PreviousReading } from '../../../shared/read-figure/previous-reading';
import { Skeleton } from '../../../shared/skeleton/skeleton';
import { StatTile } from '../../../shared/stat-tile/stat-tile';
import { YoutubeLinks } from '../../platforms/youtube-links';
import { VideoActions } from '../video-actions';
import { COUNTER_ICONS, missingFigure, VIDEO_COUNTERS } from '../video-counters';
import { VideoFacts } from '../video-row/video-facts';
import { VideoMods } from '../video-row/video-mods';
import { VideoThumbnail } from '../../../shared/video-thumbnail';
import { VideoChart } from './video-chart';

/** A followed video: its counters, the mods it is about and what each day brought. */
@Component({
  selector: 'app-video-page',
  imports: [
    Button,
    ErrorState,
    ExternalLink,
    Icon,
    Page,
    Panel,
    PreviousReading,
    RouterLink,
    Skeleton,
    StatTile,
    TranslocoPipe,
    VideoChart,
    VideoFacts,
    VideoMods,
    VideoThumbnail,
    YoutubeLinks,
  ],
  templateUrl: './video.page.html',
  styleUrl: './video.page.scss',
})
export class VideoPage implements ViewWillEnter {
  private readonly actions = inject(VideoActions);
  private readonly mods = inject(ModsStore);
  private readonly navigation = inject(NavController);
  private readonly destroyRef = inject(DestroyRef);
  private readonly editor = viewChild<unknown, ElementRef<HTMLElement>>('editor', {
    read: ElementRef,
  });
  private readonly keepFocus = focusKeeper(() => this.editor()?.nativeElement);
  protected readonly store = inject(VideoHistoryStore);
  protected readonly platforms = PLATFORMS;
  protected readonly counters = VIDEO_COUNTERS;
  protected readonly missingFigure = missingFigure;
  protected readonly counterIcons = COUNTER_ICONS;
  protected readonly icons = {
    edit: mdiPuzzleEdit,
    external: mdiOpenInNew,
    unfollow: mdiEyeOff,
  };

  readonly id = input.required({ transform: numberAttribute });

  /** The store may still hold the video of a page left behind. */
  protected readonly shown = computed(() => {
    const history = this.store.data();
    return history?.video.id === this.id() ? history : null;
  });

  ionViewWillEnter(): void {
    this.load();
    // Says which mods still have a page here.
    void this.mods.load();
  }

  protected load(): void {
    void this.store.load(this.id());
  }

  protected async editMods(video: Video): Promise<void> {
    if (await this.actions.editMods(video)) {
      await this.store.refresh();
    }
    this.keepFocus();
  }

  /** The page of a video that is not followed has nothing to show. */
  protected async unfollow(video: Video): Promise<void> {
    if ((await this.actions.unfollow(video)) && !this.destroyRef.destroyed) {
      await this.navigation.navigateBack('/videos');
    }
  }
}
