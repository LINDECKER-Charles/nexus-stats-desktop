import { Component, computed, ElementRef, inject, signal, viewChild } from '@angular/core';
import { RouterLink } from '@angular/router';
import { IonRouterLinkWithHref, type ViewWillEnter } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiFilterVariant, mdiPencilBoxMultiple, mdiPlayBoxMultiple, mdiPlus } from '@mdi/js';

import { PluralPipe } from '../../core/i18n/plural.pipe';
import { Translator } from '../../core/i18n/translator';
import type { Platform } from '../../core/ipc/bindings/Platform';
import type { Video } from '../../core/ipc/bindings/Video';
import { ModsStore } from '../../core/state/mods.store';
import { SocialStore } from '../../core/state/social.store';
import { Button } from '../../shared/button/button';
import { EmptyState } from '../../shared/empty-state/empty-state';
import { ErrorState } from '../../shared/error-state/error-state';
import { focusKeeper } from '../../shared/focus/focus-keeper';
import { Icon } from '../../shared/icon/icon';
import { Page } from '../../shared/page/page';
import { PageHeader } from '../../shared/page-header/page-header';
import { Panel } from '../../shared/panel/panel';
import { PLATFORMS } from '../../shared/platform/platforms';
import { SelectMenu, type SelectOption } from '../../shared/select-menu/select-menu';
import { Skeleton } from '../../shared/skeleton/skeleton';
import { VideoTotalsView } from './totals/video-totals';
import { VideoActions } from './video-actions';
import { filterVideos, modsOf, platformsOf } from './video-filter';
import { VideoRow } from './video-row/video-row';

@Component({
  selector: 'app-videos-page',
  imports: [
    Button,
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
    Skeleton,
    TranslocoPipe,
    VideoRow,
    VideoTotalsView,
  ],
  templateUrl: './videos.page.html',
  styleUrl: './videos.page.scss',
})
export class VideosPage implements ViewWillEnter {
  private readonly actions = inject(VideoActions);
  private readonly mods = inject(ModsStore);
  private readonly translator = inject(Translator);
  private readonly addButton = viewChild<unknown, ElementRef<HTMLElement>>('adder', {
    read: ElementRef,
  });
  private readonly keepFocus = focusKeeper(() => this.addButton()?.nativeElement);
  protected readonly social = inject(SocialStore);
  protected readonly icons = {
    add: mdiPlus,
    filter: mdiFilterVariant,
    update: mdiPencilBoxMultiple,
    video: mdiPlayBoxMultiple,
  };
  protected readonly skeletonRows = [58, 44, 66, 50];

  protected readonly videos = computed(() => this.social.data()?.videos);
  protected readonly wantedMod = signal<string | null>(null);
  protected readonly wantedPlatform = signal<Platform | null>(null);

  protected readonly modOptions = computed<SelectOption<string | null>[]>(() => [
    { value: null, label: this.translator.translate('alerts.allMods') },
    ...modsOf(this.videos() ?? []).map(({ uid, name }) => ({ value: uid, label: name })),
  ]);
  protected readonly platformOptions = computed<SelectOption<Platform | null>[]>(() => [
    { value: null, label: this.translator.translate('videos.allPlatforms') },
    ...platformsOf(this.videos() ?? []).map((value) => ({ value, label: PLATFORMS[value].name })),
  ]);
  /** Back to all of them once the last video of the one chosen is gone. */
  protected readonly modUid = computed(() => listed(this.modOptions(), this.wantedMod()));
  protected readonly platform = computed(() =>
    listed(this.platformOptions(), this.wantedPlatform()),
  );
  protected readonly visible = computed(() =>
    filterVideos(this.videos() ?? [], this.modUid(), this.platform()),
  );
  protected readonly publicMods = this.mods.uids;

  ionViewWillEnter(): void {
    void this.social.load();
    // Says which mods still have a page here.
    void this.mods.load();
  }

  protected add(): Promise<void> {
    return this.settle(this.actions.add());
  }

  protected edit(video: Video): Promise<void> {
    return this.settle(this.actions.edit(video));
  }

  protected remove(video: Video): Promise<void> {
    return this.settle(this.actions.remove(video));
  }

  private async settle(action: Promise<boolean>): Promise<void> {
    if (await action) {
      await this.social.refresh();
    }
    this.keepFocus();
  }
}

function listed<T>(options: readonly SelectOption<T | null>[], wanted: T | null): T | null {
  return options.some((option) => option.value === wanted) ? wanted : null;
}
