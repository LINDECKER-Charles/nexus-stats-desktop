import {
  afterNextRender,
  Component,
  effect,
  inject,
  Injector,
  input,
  signal,
  untracked,
  viewChildren,
} from '@angular/core';
import type { ViewWillEnter } from '@ionic/angular';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiPuzzle } from '@mdi/js';

import { PluralPipe } from '../../../core/i18n/plural.pipe';
import { Translator } from '../../../core/i18n/translator';
import type { ErrorCode } from '../../../core/ipc/bindings/ErrorCode';
import type { Leavable } from '../../../core/routing/leave.guard';
import { UnsavedInput } from '../../../core/routing/unsaved-input';
import { ActiveProfile } from '../../../core/state/active-profile';
import { ModsStore } from '../../../core/state/mods.store';
import { ActionBar } from '../../../shared/action-bar/action-bar';
import { Button } from '../../../shared/button/button';
import { Dialogs } from '../../../shared/dialog/dialogs';
import { EmptyState } from '../../../shared/empty-state/empty-state';
import { ErrorState } from '../../../shared/error-state/error-state';
import { ExternalLink } from '../../../shared/external-link/external-link';
import { Page } from '../../../shared/page/page';
import { PageHeader } from '../../../shared/page-header/page-header';
import { Panel } from '../../../shared/panel/panel';
import { Skeleton } from '../../../shared/skeleton/skeleton';
import { Toasts } from '../../../shared/toast/toasts';
import { CountField } from '../../../shared/typed-figure/count-field';
import { TypedPosts } from './typed-posts';

/** Posts under each mod: no API gives them, so the user types what they read. */
@Component({
  selector: 'app-posts-page',
  imports: [
    ActionBar,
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
    TranslocoPipe,
  ],
  providers: [TypedPosts],
  templateUrl: './posts.page.html',
  styleUrl: './posts.page.scss',
})
export class PostsPage implements Leavable, ViewWillEnter {
  private readonly profile = inject(ActiveProfile);
  private readonly dialogs = inject(Dialogs);
  private readonly toasts = inject(Toasts);
  private readonly translator = inject(Translator);
  private readonly injector = inject(Injector);
  private readonly fields = viewChildren(CountField);
  protected readonly mods = inject(ModsStore);
  protected readonly posts = inject(TypedPosts);
  protected readonly icon = mdiPuzzle;
  protected readonly skeletonRows = [58, 44, 66, 50];

  protected readonly submitted = signal(false);
  protected readonly failure = signal<ErrorCode | null>(null);

  /** `?mod=`: the mod whose page led here, whose field takes the focus. */
  readonly mod = input<string>();
  private focusedFor: string | undefined;

  constructor() {
    inject(UnsavedInput).watch(this);
    // Once per mod: the list reloads at each change of data, and must not take the focus back.
    effect(() => {
      const uid = this.mod();
      if (uid && uid !== this.focusedFor && this.mods.data()) {
        this.focusedFor = uid;
        untracked(() => this.focusField(uid));
      }
    });
  }

  ionViewWillEnter(): void {
    void this.mods.load();
  }

  canLeave(): boolean | Promise<boolean> {
    return this.posts.count() === 0 || this.confirmLeaving();
  }

  protected async submit(event: Event): Promise<void> {
    event.preventDefault();
    if (this.posts.saving() || this.posts.count() === 0) {
      return;
    }
    this.submitted.set(true);
    const wrong = this.posts.firstInvalid();
    if (wrong !== null) {
      this.focusField(wrong);
      return;
    }
    const toasts = this.toasts.ofProfile();
    this.failure.set(null);
    const failure = await this.posts.save(this.profile.require());
    this.failure.set(failure);
    this.submitted.set(false);
    if (failure === null) {
      toasts.success(this.translator.translate('posts.saved'));
    }
  }

  private async confirmLeaving(): Promise<boolean> {
    const leaving = await this.dialogs.confirm({
      heading: this.translator.translate('leave.title'),
      message: this.translator.translate('leave.posts'),
      confirmLabel: this.translator.translate('leave.confirm'),
      tone: 'danger',
    });
    if (leaving) {
      // The page may be kept behind the next one.
      this.posts.clear();
    }
    return leaving;
  }

  private focusField(uid: string): void {
    afterNextRender(
      {
        read: () =>
          this.fields()
            .find((field) => field.name() === uid)
            ?.focus(),
      },
      { injector: this.injector },
    );
  }
}
