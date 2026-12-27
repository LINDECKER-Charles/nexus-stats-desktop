import {
  afterNextRender,
  Component,
  computed,
  inject,
  Injector,
  linkedSignal,
  signal,
  viewChildren,
} from '@angular/core';
import type { ViewWillEnter } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiPlayBoxMultiple, mdiPuzzle } from '@mdi/js';

import { PluralPipe } from '../../../core/i18n/plural.pipe';
import { Translator } from '../../../core/i18n/translator';
import type { Leavable } from '../../../core/routing/leave.guard';
import { ActiveProfile } from '../../../core/state/active-profile';
import { ModsStore } from '../../../core/state/mods.store';
import { SocialStore } from '../../../core/state/social.store';
import { Button } from '../../../shared/button/button';
import { Dialogs } from '../../../shared/dialog/dialogs';
import { EmptyState } from '../../../shared/empty-state/empty-state';
import { ErrorState } from '../../../shared/error-state/error-state';
import { ExternalLink } from '../../../shared/external-link/external-link';
import { Page } from '../../../shared/page/page';
import { PageHeader } from '../../../shared/page-header/page-header';
import { Panel } from '../../../shared/panel/panel';
import { PLATFORMS } from '../../../shared/platform/platforms';
import { Skeleton } from '../../../shared/skeleton/skeleton';
import { type TabOption, Tabs } from '../../../shared/tabs/tabs';
import { Toasts } from '../../../shared/toast/toasts';
import { CountField } from '../../../shared/typed-figure/count-field';
import { VIDEO_COUNTERS } from '../counters';
import {
  type FigureKind,
  NO_FAILURE,
  type SaveFailures,
  TypedFigures,
  videoKey,
} from './typed-figures';

/** Every number that only the user can read, typed in one go. */
@Component({
  selector: 'app-figures-page',
  imports: [
    Button,
    CountField,
    EmptyState,
    ErrorState,
    ExternalLink,
    Page,
    PageHeader,
    Panel,
    PluralPipe,
    Skeleton,
    Tabs,
    TranslocoPipe,
  ],
  providers: [TypedFigures],
  templateUrl: './figures.page.html',
  styleUrl: './figures.page.scss',
})
export class FiguresPage implements Leavable, ViewWillEnter {
  private readonly profile = inject(ActiveProfile);
  private readonly social = inject(SocialStore);
  private readonly allMods = inject(ModsStore);
  private readonly dialogs = inject(Dialogs);
  private readonly toasts = inject(Toasts);
  private readonly translator = inject(Translator);
  private readonly injector = inject(Injector);
  private readonly fields = viewChildren(CountField);
  protected readonly figures = inject(TypedFigures);
  protected readonly icons = { mods: mdiPuzzle, video: mdiPlayBoxMultiple };
  protected readonly platforms = PLATFORMS;
  protected readonly counters = VIDEO_COUNTERS;
  protected readonly videoKey = videoKey;
  protected readonly skeletonRows = [58, 44, 66, 50];

  protected readonly videos = computed(() => this.social.data()?.videos);
  protected readonly mods = this.allMods.data;
  protected readonly error = computed(() => this.social.error() ?? this.allMods.error());
  /** Without any video, the posts of the mods are all there is to type. */
  protected readonly kind = linkedSignal<boolean, FigureKind>({
    source: () => this.videos()?.length === 0,
    computation: (none, previous) => (none ? 'mods' : (previous?.value ?? 'videos')),
  });
  protected readonly submitted = signal(false);
  protected readonly failures = signal<SaveFailures>(NO_FAILURE);
  protected readonly tabs = computed<TabOption<FigureKind>[]>(() => [
    { value: 'videos', label: this.translator.translate('nav.videos') },
    { value: 'mods', label: this.translator.translate('nav.mods') },
  ]);

  ionViewWillEnter(): void {
    this.load();
  }

  async canLeave(): Promise<boolean> {
    if (this.figures.count() === 0) {
      return true;
    }
    const leaving = await this.dialogs.confirm({
      heading: this.translator.translate('videos.figures.leaveTitle'),
      message: this.translator.translate('videos.figures.leaveMessage'),
      confirmLabel: this.translator.translate('videos.figures.leave'),
      tone: 'danger',
    });
    if (leaving) {
      // The page may be kept behind the next one.
      this.figures.clear();
    }
    return leaving;
  }

  protected load(): void {
    void this.social.load();
    void this.allMods.load();
  }

  protected async submit(event: Event): Promise<void> {
    event.preventDefault();
    if (this.figures.saving() || this.figures.count() === 0) {
      return;
    }
    this.submitted.set(true);
    const wrong = this.figures.firstInvalid(this.kind());
    if (wrong) {
      this.kind.set(wrong.kind);
      this.focusField(wrong.key);
      return;
    }
    const toasts = this.toasts.ofProfile();
    this.failures.set(NO_FAILURE);
    const failures = await this.figures.save(this.profile.require());
    this.failures.set(failures);
    this.submitted.set(false);
    if (failures.videos === null && failures.mods === null) {
      toasts.success(this.translator.translate('videos.figures.saved'));
    }
  }

  private focusField(key: string): void {
    afterNextRender(
      {
        read: () =>
          this.fields()
            .find((field) => field.name() === key)
            ?.focus(),
      },
      { injector: this.injector },
    );
  }
}
