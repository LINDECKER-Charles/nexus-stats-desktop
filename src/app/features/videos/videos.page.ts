import { Component, computed, ElementRef, inject, signal, viewChild } from '@angular/core';
import { RouterLink } from '@angular/router';
import { IonRouterLinkWithHref, type ViewWillEnter } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiFilterVariant, mdiPlayBoxMultiple, mdiPlus, mdiRefresh } from '@mdi/js';

import { PluralPipe } from '../../core/i18n/plural.pipe';
import { Translator } from '../../core/i18n/translator';
import type { Channel } from '../../core/ipc/bindings/Channel';
import type { Platform } from '../../core/ipc/bindings/Platform';
import type { PlatformAccess } from '../../core/ipc/bindings/PlatformAccess';
import { ActiveProfile } from '../../core/state/active-profile';
import { ModsStore } from '../../core/state/mods.store';
import { PlatformsStore } from '../../core/state/platforms.store';
import { VideoCommands } from '../../core/state/video-commands';
import { VideosStore } from '../../core/state/videos.store';
import { Button } from '../../shared/button/button';
import { EmptyState } from '../../shared/empty-state/empty-state';
import { ErrorState } from '../../shared/error-state/error-state';
import { focusKeeper } from '../../shared/focus/focus-keeper';
import { Icon } from '../../shared/icon/icon';
import { Page } from '../../shared/page/page';
import { PageHeader } from '../../shared/page-header/page-header';
import { Panel } from '../../shared/panel/panel';
import { SelectMenu, type SelectOption } from '../../shared/select-menu/select-menu';
import { Toasts } from '../../shared/toast/toasts';
import { PlatformConnection } from '../platforms/platform-connection';
import { YoutubeLinks } from '../platforms/youtube-links';
import { ChannelNotices } from './notices/channel-notices';
import { ConnectChannels } from './notices/connect-channels';
import { VideoTotals } from './totals/video-totals';
import { filterVideos, listed, modsOf, platformOptions } from './video-filter';
import { VideoList } from './video-list';
import { VideoListSkeleton } from './video-list-skeleton';

@Component({
  selector: 'app-videos-page',
  imports: [
    Button,
    ChannelNotices,
    ConnectChannels,
    EmptyState,
    ErrorState,
    Icon,
    IonRouterLinkWithHref,
    Page,
    PageHeader,
    Panel,
    PluralPipe,
    RouterLink,
    SelectMenu,
    TranslocoPipe,
    VideoList,
    VideoListSkeleton,
    VideoTotals,
    YoutubeLinks,
  ],
  templateUrl: './videos.page.html',
  styleUrl: './videos.page.scss',
})
export class VideosPage implements ViewWillEnter {
  private readonly profile = inject(ActiveProfile);
  private readonly mods = inject(ModsStore);
  private readonly toasts = inject(Toasts);
  private readonly translator = inject(Translator);
  private readonly adder = viewChild<unknown, ElementRef<HTMLElement>>('adder', {
    read: ElementRef,
  });
  private readonly keepFocus = focusKeeper(() => this.adder()?.nativeElement);
  private readonly connection = inject(PlatformConnection);
  protected readonly commands = inject(VideoCommands);
  protected readonly platforms = inject(PlatformsStore);
  protected readonly store = inject(VideosStore);
  protected readonly icons = {
    add: mdiPlus,
    filter: mdiFilterVariant,
    update: mdiRefresh,
    video: mdiPlayBoxMultiple,
  };

  private readonly videos = computed(() => this.store.data()?.videos ?? []);
  /** Without any channel, nothing can be done as long as the platforms are not known. */
  protected readonly platformsFailure = computed(() =>
    this.platforms.data() === null ? this.platforms.error() : null,
  );
  protected readonly wantedMod = signal<string | null>(null);
  protected readonly wantedPlatform = signal<Platform | null>(null);

  protected readonly modOptions = computed<SelectOption<string | null>[]>(() => [
    { value: null, label: this.translator.translate('alerts.allMods') },
    ...modsOf(this.videos()).map(({ uid, name }) => ({ value: uid, label: name })),
  ]);
  protected readonly platformOptions = computed(() =>
    platformOptions(this.videos(), this.translator.translate('videos.allPlatforms')),
  );
  /** Back to all of them once the last video of the one chosen is gone. */
  protected readonly modUid = computed(() => listed(this.modOptions(), this.wantedMod()));
  protected readonly platform = computed(() =>
    listed(this.platformOptions(), this.wantedPlatform()),
  );
  protected readonly visible = computed(() =>
    filterVideos(this.videos(), this.modUid(), this.platform()),
  );

  ionViewWillEnter(): void {
    void this.store.load();
    void this.platforms.load();
    // Says which mods still have a page here.
    void this.mods.load();
  }

  protected async read(): Promise<void> {
    if (this.commands.reading()) {
      return;
    }
    const toasts = this.toasts.ofProfile();
    try {
      await this.commands.read(this.profile.require());
      toasts.success(this.translator.translate('videos.updated'));
    } catch (error) {
      toasts.showError(error);
    }
  }

  protected async connect(access: PlatformAccess, channel: Channel | null = null): Promise<void> {
    await this.settle(await this.connection.connect(access, channel));
  }

  protected async settle(changed: boolean): Promise<void> {
    if (changed) {
      await this.store.refresh();
    }
    this.keepFocus();
  }
}
