import { Component, computed, DestroyRef, ElementRef, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';
import { NavController, type ViewWillEnter } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiPlayBoxMultiple } from '@mdi/js';

import { PluralPipe } from '../../../core/i18n/plural.pipe';
import { Translator } from '../../../core/i18n/translator';
import type { Channel } from '../../../core/ipc/bindings/Channel';
import type { ErrorCode } from '../../../core/ipc/bindings/ErrorCode';
import type { PlatformAccess } from '../../../core/ipc/bindings/PlatformAccess';
import type { Leavable } from '../../../core/routing/leave.guard';
import { UnsavedInput } from '../../../core/routing/unsaved-input';
import { ActiveProfile } from '../../../core/state/active-profile';
import { ModsStore } from '../../../core/state/mods.store';
import { PlatformsStore } from '../../../core/state/platforms.store';
import { VideoLibraryStore } from '../../../core/state/video-library.store';
import { VideosStore } from '../../../core/state/videos.store';
import { ActionBar } from '../../../shared/action-bar/action-bar';
import { Button } from '../../../shared/button/button';
import { Dialogs } from '../../../shared/dialog/dialogs';
import { EmptyState } from '../../../shared/empty-state/empty-state';
import { ErrorState } from '../../../shared/error-state/error-state';
import { focusKeeper } from '../../../shared/focus/focus-keeper';
import { Page } from '../../../shared/page/page';
import { Panel } from '../../../shared/panel/panel';
import { Toasts } from '../../../shared/toast/toasts';
import { PlatformConnection } from '../../platforms/platform-connection';
import { YoutubeLinks } from '../../platforms/youtube-links';
import { ConnectChannels } from '../notices/connect-channels';
import { EmptyLibrary } from '../notices/empty-library';
import { VideoActions } from '../video-actions';
import { VideoListSkeleton } from '../video-list-skeleton';
import { PickList } from './pick-list';
import { PickedLines } from './picked-lines';
import { VideoPicks } from './video-picks';

/** Videos to follow: picked among those of the channels, then linked to the mods. */
@Component({
  selector: 'app-add-videos-page',
  imports: [
    ActionBar,
    Button,
    ConnectChannels,
    EmptyLibrary,
    EmptyState,
    ErrorState,
    Page,
    Panel,
    PickedLines,
    PickList,
    PluralPipe,
    RouterLink,
    TranslocoPipe,
    VideoListSkeleton,
    YoutubeLinks,
  ],
  providers: [VideoPicks],
  templateUrl: './add-videos.page.html',
  styleUrl: './add-videos.page.scss',
})
export class AddVideosPage implements Leavable, ViewWillEnter {
  private readonly profile = inject(ActiveProfile);
  private readonly actions = inject(VideoActions);
  private readonly library = inject(VideoLibraryStore);
  private readonly videos = inject(VideosStore);
  private readonly mods = inject(ModsStore);
  private readonly platforms = inject(PlatformsStore);
  private readonly dialogs = inject(Dialogs);
  private readonly toasts = inject(Toasts);
  private readonly translator = inject(Translator);
  private readonly navigation = inject(NavController);
  private readonly destroyRef = inject(DestroyRef);
  private readonly connection = inject(PlatformConnection);
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  private readonly keepFocus = focusKeeper(
    () => this.host.querySelector<HTMLElement>('app-pick-list input') ?? undefined,
  );
  protected readonly picks = inject(VideoPicks);
  protected readonly icon = mdiPlayBoxMultiple;

  protected readonly failure = signal<ErrorCode | null>(null);
  /** Without any channel, nothing can be done as long as the platforms are not known. */
  private readonly platformsFailure = computed(() =>
    this.channels()?.length === 0 && this.platforms.data() === null ? this.platforms.error() : null,
  );
  protected readonly channels = computed(() => this.videos.data()?.channels);
  protected readonly error = computed(
    () =>
      this.platformsFailure() ?? this.library.error() ?? this.videos.error() ?? this.mods.error(),
  );
  protected readonly state = computed(() => {
    const library = this.library.data();
    const channels = this.channels();
    if (!library || !channels || !this.mods.data()) {
      return this.error() ? 'error' : 'loading';
    }
    if (channels.length === 0) {
      return this.platformsFailure() ? 'error' : 'connect';
    }
    if (library.length === 0) {
      return 'library';
    }
    return this.picks.candidates()?.length === 0 ? 'allFollowed' : 'ready';
  });

  constructor() {
    inject(UnsavedInput).watch(this);
  }

  ionViewWillEnter(): void {
    this.load();
  }

  protected load(): void {
    void this.library.load();
    void this.videos.load();
    void this.mods.load();
    void this.platforms.load();
  }

  canLeave(): boolean | Promise<boolean> {
    return this.picks.lines().length === 0 || this.confirmLeaving();
  }

  /** The videos of the channel take the place of the button that had the focus. */
  protected async connect(access: PlatformAccess, channel: Channel | null = null): Promise<void> {
    await this.settle(await this.connection.connect(access, channel));
  }

  protected async read(): Promise<void> {
    await this.settle(await this.actions.read());
  }

  protected async save(): Promise<void> {
    const count = this.picks.lines().length;
    if (this.picks.saving() || count === 0) {
      return;
    }
    const toasts = this.toasts.ofProfile();
    this.failure.set(null);
    const failure = await this.picks.save(this.profile.require());
    this.failure.set(failure);
    if (failure === null) {
      toasts.success(this.translator.plural('videos.followed', count));
      if (!this.destroyRef.destroyed) {
        await this.navigation.navigateBack('/videos');
      }
    }
  }

  private async settle(changed: boolean): Promise<void> {
    if (changed) {
      await Promise.all([this.library.refresh(), this.videos.refresh()]);
    }
    this.keepFocus();
  }

  private async confirmLeaving(): Promise<boolean> {
    const leaving = await this.dialogs.confirm({
      heading: this.translator.translate('leave.title'),
      message: this.translator.translate('leave.videos'),
      confirmLabel: this.translator.translate('leave.confirm'),
      tone: 'danger',
    });
    if (leaving) {
      // The page may be kept behind the next one.
      this.picks.clear();
    }
    return leaving;
  }
}
