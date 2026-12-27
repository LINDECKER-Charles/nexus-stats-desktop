import {
  Component,
  computed,
  DestroyRef,
  inject,
  input,
  linkedSignal,
  signal,
} from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { Translator } from '../../../core/i18n/translator';
import type { ErrorCode } from '../../../core/ipc/bindings/ErrorCode';
import type { Video } from '../../../core/ipc/bindings/Video';
import { toIpcError } from '../../../core/ipc/ipc-error';
import { ModsStore } from '../../../core/state/mods.store';
import { VideoCommands } from '../../../core/state/video-commands';
import { Button } from '../../../shared/button/button';
import { DialogRef } from '../../../shared/dialog/dialog-ref';
import { ModalFrame } from '../../../shared/dialog/modal-frame';
import { ModsChecklist } from '../../../shared/mods-checklist/mods-checklist';
import { Toasts } from '../../../shared/toast/toasts';
import { withLinkedMods } from '../linkable-mods';

/** Says again which mods a followed video is about. */
@Component({
  selector: 'app-video-mods-dialog',
  imports: [Button, ModalFrame, ModsChecklist, TranslocoPipe],
  template: `
    <app-modal-frame [heading]="'videos.editMods' | transloco" (closed)="close()">
      <p class="title nsd-body-md nsd-semibold nsd-strong">{{ video().title }}</p>
      <p class="hint nsd-body-sm nsd-subdued">{{ 'videos.modsHint' | transloco }}</p>
      <app-mods-checklist [mods]="mods()" [pinned]="linked()" [(selected)]="selected" />
      @if (failure(); as code) {
        <p class="nsd-field-error" role="alert">
          {{ 'errors.' + code + '.title' | transloco }}.
          {{ 'errors.' + code + '.message' | transloco }}
        </p>
      }
      <ng-container modalFooter>
        <button type="button" appButton="secondary" (click)="close()">
          {{ 'common.cancel' | transloco }}
        </button>
        <button type="button" appButton="primary" [busy]="saving()" (click)="save()">
          {{ 'common.save' | transloco }}
        </button>
      </ng-container>
    </app-modal-frame>
  `,
  styles: `
    .title {
      overflow-wrap: anywhere;
    }

    .hint {
      margin: 4px 0 12px;
    }

    app-mods-checklist {
      margin: 0 -12px;
    }
  `,
})
export class VideoModsDialog {
  private readonly dialog = inject(DialogRef);
  private readonly commands = inject(VideoCommands);
  private readonly toasts = inject(Toasts);
  private readonly translator = inject(Translator);
  private readonly destroyRef = inject(DestroyRef);
  private readonly tracked = inject(ModsStore);

  /** Profile that the video belongs to: another one may be on screen when it is saved. */
  readonly memberId = input.required<number>();
  readonly video = input.required<Video>();

  protected readonly mods = computed(() => withLinkedMods(this.tracked.data() ?? [], this.video()));
  protected readonly linked = computed<ReadonlySet<string>>(
    () => new Set(this.video().mods.map(({ uid }) => uid)),
  );
  protected readonly selected = linkedSignal(() => this.linked());
  protected readonly saving = signal(false);
  protected readonly failure = signal<ErrorCode | null>(null);

  constructor() {
    void this.tracked.load();
  }

  protected close(): void {
    this.dialog.close();
  }

  protected async save(): Promise<void> {
    if (this.saving()) {
      return;
    }
    const toasts = this.toasts.ofProfile();
    this.saving.set(true);
    this.failure.set(null);
    try {
      const link = { videoId: this.video().id, modUids: [...this.selected()] };
      await this.commands.follow(this.memberId(), [link]);
      toasts.success(this.translator.translate('videos.modsSaved'));
      this.dialog.close(true);
    } catch (error) {
      if (this.destroyRef.destroyed) {
        toasts.showError(error);
      } else {
        this.failure.set(toIpcError(error).code);
      }
    } finally {
      this.saving.set(false);
    }
  }
}
