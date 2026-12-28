import { Component, computed, inject } from '@angular/core';
import { RouterLink } from '@angular/router';
import { IonRouterLinkWithHref } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiChevronRight } from '@mdi/js';

import { Translator } from '../../core/i18n/translator';
import { currentUrl } from '../../core/routing/current-url';
import { modUidIn, videoIdIn } from '../../core/routing/detail-url';
import { ModDetailStore } from '../../core/state/mod-detail.store';
import { SessionStore } from '../../core/state/session.store';
import { VideoHistoryStore } from '../../core/state/video-history.store';
import { Icon } from '../../shared/icon/icon';
import { navigationItemFor, subpageTitle } from '../navigation';
import { AccountMenu } from './account-menu';
import { SyncControl } from './sync-control';

/** Where the user is, how fresh the data is, and whose statistics these are. */
import { UpdateControl } from '../update-control';
import { CloudControl } from '../cloud-control';

@Component({
  selector: 'app-top-bar',
  imports: [
    UpdateControl,
    CloudControl,
    AccountMenu,
    Icon,
    IonRouterLinkWithHref,
    RouterLink,
    SyncControl,
    TranslocoPipe,
  ],
  templateUrl: './top-bar.html',
  styleUrl: './top-bar.scss',
  host: { role: 'banner' },
})
export class TopBar {
  private readonly mod = inject(ModDetailStore);
  private readonly video = inject(VideoHistoryStore);
  private readonly session = inject(SessionStore);
  private readonly translator = inject(Translator);
  protected readonly separator = mdiChevronRight;

  private readonly url = currentUrl();
  protected readonly section = computed(() => navigationItemFor(this.url()));
  /** Shown on a narrow window, where the account button has no room for a name. */
  protected readonly owner = computed(() =>
    this.session.profiles().length > 1 ? this.session.account()?.name : null,
  );
  /** Set below the page of a section. The name of a mod or of a video comes once it is loaded. */
  protected readonly crumb = computed(() => {
    const url = this.url();
    const uid = modUidIn(url);
    if (uid !== null) {
      const overview = this.mod.data()?.overview;
      return overview?.uid === uid ? overview.name : this.translator.translate('modDetail.title');
    }
    const videoId = videoIdIn(url);
    if (videoId !== null) {
      const video = this.video.data()?.video;
      return video?.id === videoId ? video.title : this.translator.translate('videos.detail');
    }
    const subpage = subpageTitle(url);
    return subpage && this.translator.translate(subpage);
  });
}
