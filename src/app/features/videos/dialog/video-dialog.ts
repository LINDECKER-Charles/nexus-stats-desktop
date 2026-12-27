import {
  afterNextRender,
  Component,
  computed,
  DestroyRef,
  ElementRef,
  inject,
  Injector,
  input,
  linkedSignal,
  type OnInit,
  signal,
  untracked,
  viewChild,
  viewChildren,
} from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { Clock } from '../../../core/format/clock';
import { Translator } from '../../../core/i18n/translator';
import type { ErrorCode } from '../../../core/ipc/bindings/ErrorCode';
import type { Video } from '../../../core/ipc/bindings/Video';
import type { VideoPreview } from '../../../core/ipc/bindings/VideoPreview';
import { toIpcError } from '../../../core/ipc/ipc-error';
import { ModsStore } from '../../../core/state/mods.store';
import { SocialStore } from '../../../core/state/social.store';
import { SocialCommands } from '../../../core/state/social-commands';
import { Button } from '../../../shared/button/button';
import { DialogRef } from '../../../shared/dialog/dialog-ref';
import { ModalFrame } from '../../../shared/dialog/modal-frame';
import { ModsChecklist } from '../../../shared/mods-checklist/mods-checklist';
import { PLATFORMS } from '../../../shared/platform/platforms';
import { SelectMenu, type SelectOption } from '../../../shared/select-menu/select-menu';
import { Toasts } from '../../../shared/toast/toasts';
import { CountField } from '../../../shared/typed-figure/count-field';
import { VIDEO_COUNTERS, type VideoCounter } from '../counters';
import { LinkPreview } from './link-preview';
import {
  draftOf,
  hasInvalidCount,
  linkErrorKey,
  newVideoForm,
  type VideoForm,
  videoFormOf,
  withModsOf,
} from './video-form';

let nextId = 0;

/** Adds or edits a video. Never waits for its title: everything can be typed by hand. */
@Component({
  selector: 'app-video-dialog',
  imports: [Button, CountField, ModalFrame, ModsChecklist, SelectMenu, TranslocoPipe],
  providers: [LinkPreview],
  templateUrl: './video-dialog.html',
  styleUrl: './video-dialog.scss',
})
export class VideoDialog implements OnInit {
  private readonly dialog = inject(DialogRef);
  private readonly commands = inject(SocialCommands);
  private readonly social = inject(SocialStore);
  private readonly allMods = inject(ModsStore);
  private readonly lookup = inject(LinkPreview);
  private readonly toasts = inject(Toasts);
  private readonly translator = inject(Translator);
  private readonly destroyRef = inject(DestroyRef);
  private readonly injector = inject(Injector);
  private readonly linkField = viewChild.required<ElementRef<HTMLInputElement>>('link');
  private readonly titleField = viewChild.required<ElementRef<HTMLInputElement>>('title');
  private readonly dayField = viewChild.required<ElementRef<HTMLInputElement>>('day');
  private readonly editButton = viewChild<unknown, ElementRef<HTMLElement>>('edit', {
    read: ElementRef,
  });
  private readonly countFields = viewChildren(CountField);
  protected readonly today = inject(Clock).today;
  protected readonly counters = VIDEO_COUNTERS;
  protected readonly formId = `nsd-video-form-${nextId++}`;

  /** Profile that the video belongs to: another one may be on screen when it is saved. */
  readonly memberId = input.required<number>();
  /** `null` to add a video. */
  readonly video = input<Video | null>(null);
  /** Mod that a new video is about. */
  readonly modUid = input<string | null>(null);

  /** Video being edited, possibly one that turned out to be recorded already. */
  protected readonly target = linkedSignal(() => this.video());
  protected readonly form = linkedSignal<VideoForm>(() => {
    const video = this.video();
    return video ? videoFormOf(video) : newVideoForm(this.modUid());
  });
  protected readonly saving = signal(false);
  protected readonly submitted = signal(false);
  protected readonly dayWrong = signal(false);
  private readonly refusal = signal<ErrorCode | null>(null);
  /** A link is not judged while it is being typed. */
  private readonly linkLeft = signal(false);
  private readonly titleTyped = signal(false);

  protected readonly known = computed(() =>
    this.target() ? null : (this.lookup.preview()?.known ?? null),
  );
  protected readonly linkError = computed(() => {
    if (!this.linkLeft() && !this.submitted()) {
      return null;
    }
    const missing = this.submitted() && this.form().link.trim() === '';
    return missing
      ? 'videos.form.missingLink'
      : linkErrorKey(this.refusal() ?? this.lookup.failure());
  });
  protected readonly failure = computed(() =>
    linkErrorKey(this.refusal()) === null ? this.refusal() : null,
  );
  protected readonly linkStatus = computed(() => {
    const preview = this.lookup.preview();
    if (this.lookup.looking()) {
      return this.translator.translate('videos.form.looking');
    }
    return preview
      ? this.translator.translate(preview.title ? 'videos.form.found' : 'videos.form.typeTitle', {
          platform: PLATFORMS[preview.platform].name,
        })
      : this.translator.translate('videos.form.linkHint');
  });
  protected readonly titleMissing = computed(
    () => this.submitted() && this.form().title.trim() === '',
  );

  protected readonly mods = computed(() => withModsOf(this.target(), this.allMods.data() ?? []));
  /** Those ticked from the start, or the user could not tell that they are. */
  protected readonly pinnedMods = computed(() => {
    this.target();
    return untracked(this.form).modUids;
  });
  protected readonly accounts = computed(() => {
    const platform = this.target()?.platform ?? this.lookup.preview()?.platform;
    return (this.social.data()?.accounts ?? []).filter((account) => account.platform === platform);
  });
  protected readonly accountOptions = computed<SelectOption<number | null>[]>(() => [
    { value: null, label: this.translator.translate('videos.form.noAccount') },
    ...this.accounts().map(({ id, name }) => ({ value: id, label: name })),
  ]);
  /** The one chosen for a former link may be on another platform. */
  protected readonly accountId = computed(() => {
    const { accountId } = this.form();
    const isListed = this.accounts().some((account) => account.id === accountId);
    return isListed || this.social.data() === null ? accountId : null;
  });

  ngOnInit(): void {
    void this.allMods.load();
    void this.social.load();
  }

  protected edit(changes: Partial<VideoForm>): void {
    this.form.update((form) => ({ ...form, ...changes }));
    this.refusal.set(null);
  }

  protected editCount(counter: VideoCounter, text: string): void {
    this.edit({ counts: { ...this.form().counts, [counter]: text } });
  }

  protected typeTitle(title: string): void {
    this.titleTyped.set(title.trim() !== '');
    this.edit({ title });
  }

  protected typeLink(link: string): void {
    this.edit({ link, thumbnailUrl: null, ...(!this.titleTyped() && { title: '' }) });
    this.linkLeft.set(false);
    this.lookup.schedule(this.memberId(), link, this.fill);
  }

  protected pasted(): void {
    // The field has its new value once the event is over.
    setTimeout(() => {
      this.leaveLink();
    });
  }

  protected leaveLink(): void {
    if (this.target() === null && !this.destroyRef.destroyed) {
      this.linkLeft.set(true);
      void this.lookup.look(this.memberId(), this.form().link, this.fill);
    }
  }

  protected editKnown(video: Video): void {
    const { counts } = this.form();
    this.target.set(video);
    this.form.set({ ...videoFormOf(video, this.modUid()), counts });
    this.submitted.set(false);
    this.refusal.set(null);
    this.lookup.forget();
    this.focusOn(() => this.titleField().nativeElement);
  }

  protected checkDay(): void {
    const { value, validity } = this.dayField().nativeElement;
    // An incomplete day reads as an empty text: only the browser knows that something was typed.
    this.dayWrong.set(validity.badInput || value > this.today());
  }

  protected close(): void {
    this.dialog.close();
  }

  protected async submit(event: Event): Promise<void> {
    event.preventDefault();
    this.submitted.set(true);
    this.checkDay();
    if (!this.isValid()) {
      this.focusOn(() => this.firstWrongField());
      return;
    }
    if (!this.saving()) {
      await this.save();
    }
  }

  private async save(): Promise<void> {
    const toasts = this.toasts.ofProfile();
    const id = this.target()?.id ?? null;
    this.saving.set(true);
    this.refusal.set(null);
    try {
      const draft = draftOf(this.form(), this.accountId());
      await this.commands.saveVideo(this.memberId(), id, draft);
      toasts.success(
        this.translator.translate(id === null ? 'videos.form.created' : 'videos.form.saved'),
      );
      this.dialog.close(true);
    } catch (error) {
      // The dialog may have been left with Escape while the video was being saved.
      if (this.destroyRef.destroyed) {
        toasts.showError(error);
      } else {
        this.refuse(toIpcError(error).code);
      }
    } finally {
      this.saving.set(false);
    }
  }

  private refuse(code: ErrorCode): void {
    this.refusal.set(code);
    if (code === 'alreadyExists') {
      // Saved before the answer about its link, or added elsewhere meanwhile.
      this.lookup.forget();
      void this.lookup.look(this.memberId(), this.form().link, this.fill);
    }
    if (linkErrorKey(code) !== null) {
      this.focusOn(() => this.linkField().nativeElement);
    }
  }

  private readonly fill = ({ known, thumbnailUrl, title }: VideoPreview): void => {
    if (known || this.target()) {
      return;
    }
    this.form.update((form) => ({
      ...form,
      thumbnailUrl,
      title: this.titleTyped() ? form.title : (title ?? ''),
    }));
  };

  private isValid(): boolean {
    return (
      this.known() === null &&
      this.linkError() === null &&
      !this.titleMissing() &&
      !this.dayWrong() &&
      !hasInvalidCount(this.form())
    );
  }

  private firstWrongField(): { focus(): void } | undefined {
    if (this.known() || this.linkError()) {
      return this.editButton()?.nativeElement ?? this.linkField().nativeElement;
    }
    if (this.titleMissing()) {
      return this.titleField().nativeElement;
    }
    return this.dayWrong()
      ? this.dayField().nativeElement
      : this.countFields().find((field) => field.invalid());
  }

  private focusOn(field: () => { focus(): void } | undefined): void {
    afterNextRender({ read: () => field()?.focus() }, { injector: this.injector });
  }
}
