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
  signal,
  viewChild,
} from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import { Translator } from '../../../core/i18n/translator';
import type { ErrorCode } from '../../../core/ipc/bindings/ErrorCode';
import type { SocialAccount } from '../../../core/ipc/bindings/SocialAccount';
import { toIpcError } from '../../../core/ipc/ipc-error';
import { SocialCommands } from '../../../core/state/social-commands';
import { Button } from '../../../shared/button/button';
import { DialogRef } from '../../../shared/dialog/dialog-ref';
import { ModalFrame } from '../../../shared/dialog/modal-frame';
import { Toasts } from '../../../shared/toast/toasts';
import { CountField } from '../../../shared/typed-figure/count-field';
import { typedCount } from '../../../shared/typed-figure/read-count';

let nextId = 0;

/** Adds an account, renames it, or records its followers of the day. */
@Component({
  selector: 'app-social-account-dialog',
  imports: [Button, CountField, ModalFrame, TranslocoPipe],
  templateUrl: './social-account-dialog.html',
  styles: `
    .form {
      display: grid;
      grid-template-columns: minmax(0, 1fr);
      gap: 24px;
    }
  `,
})
export class SocialAccountDialog {
  private readonly dialog = inject(DialogRef);
  private readonly commands = inject(SocialCommands);
  private readonly toasts = inject(Toasts);
  private readonly translator = inject(Translator);
  private readonly destroyRef = inject(DestroyRef);
  private readonly injector = inject(Injector);
  private readonly linkField = viewChild.required<ElementRef<HTMLInputElement>>('link');
  private readonly followersField = viewChild.required(CountField);
  protected readonly formId = `nsd-social-account-${nextId++}`;

  readonly memberId = input.required<number>();
  /** `null` to add an account. */
  readonly account = input<SocialAccount | null>(null);

  /** Set as soon as a new account is saved, so that a second try does not add it again. */
  protected readonly target = linkedSignal(() => this.account());
  protected readonly link = linkedSignal(() => this.account()?.url ?? '');
  protected readonly name = linkedSignal(() => this.account()?.name ?? '');
  protected readonly followers = signal('');
  protected readonly saving = signal(false);
  protected readonly submitted = signal(false);
  private readonly refusal = signal<ErrorCode | null>(null);

  protected readonly linkError = computed(() =>
    this.submitted() && this.link().trim() === ''
      ? 'settings.social.missingLink'
      : linkErrorKey(this.refusal()),
  );
  protected readonly failure = computed(() =>
    linkErrorKey(this.refusal()) === null ? this.refusal() : null,
  );

  protected typeLink(link: string): void {
    this.link.set(link);
    this.refusal.set(null);
  }

  protected close(): void {
    this.dialog.close();
  }

  protected async submit(event: Event): Promise<void> {
    event.preventDefault();
    this.submitted.set(true);
    if (this.link().trim() === '') {
      this.focusLink();
    } else if (this.followersField().invalid()) {
      this.followersField().focus();
    } else if (!this.saving()) {
      await this.save();
    }
  }

  private async save(): Promise<void> {
    const isNew = this.account() === null;
    this.saving.set(true);
    this.refusal.set(null);
    try {
      await this.send();
      this.toasts.success(
        this.translator.translate(isNew ? 'settings.social.created' : 'settings.social.saved'),
      );
      this.dialog.close();
    } catch (error) {
      if (this.destroyRef.destroyed) {
        this.toasts.showError(error);
      } else {
        this.refusal.set(toIpcError(error).code);
        this.focusLinkIfWrong();
      }
    } finally {
      this.saving.set(false);
    }
  }

  private async send(): Promise<void> {
    const memberId = this.memberId();
    const followers = typedCount(this.followers());
    const draft = { url: this.link().trim(), name: this.name().trim() };
    const saved = await this.commands.saveAccount(memberId, this.target()?.id ?? null, draft);
    this.target.set(saved);
    if (followers !== null) {
      await this.commands.recordFollowers(memberId, saved.id, followers);
    }
  }

  private focusLinkIfWrong(): void {
    if (this.linkError()) {
      this.focusLink();
    }
  }

  private focusLink(): void {
    afterNextRender(
      { read: () => this.linkField().nativeElement.focus() },
      { injector: this.injector },
    );
  }
}

function linkErrorKey(code: ErrorCode | null) {
  switch (code) {
    case 'shortLink':
      return 'settings.social.short';
    case 'unsupportedLink':
      return 'settings.social.unsupported';
    case 'alreadyExists':
      return 'settings.social.exists';
    default:
      return null;
  }
}
