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
  viewChildren,
} from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';

import type { TranslationKey } from '../../core/i18n/translation-key';
import { Translator } from '../../core/i18n/translator';
import type { AccessGrant } from '../../core/ipc/bindings/AccessGrant';
import type { ErrorCode } from '../../core/ipc/bindings/ErrorCode';
import type { PlatformAccess } from '../../core/ipc/bindings/PlatformAccess';
import { toIpcError } from '../../core/ipc/ipc-error';
import { PlatformsStore } from '../../core/state/platforms.store';
import { Button } from '../../shared/button/button';
import { DialogRef } from '../../shared/dialog/dialog-ref';
import { ModalFrame } from '../../shared/dialog/modal-frame';
import { ExternalLink } from '../../shared/external-link/external-link';
import { PLATFORMS } from '../../shared/platform/platforms';
import { Toasts } from '../../shared/toast/toasts';
import { CLIENT_ID_LABEL, GUIDES } from './guides';
import { YoutubeLinks } from './youtube-links';

/** In the order of the screen. */
const FIELDS = ['clientId', 'clientSecret'] as const;
type FieldName = (typeof FIELDS)[number];

let nextId = 0;

/**
 * Guides the user through a platform, then waits for its answer. What is typed stays in the fields,
 * out of any signal, until the platform accepts it or the dialog closes: Google shows the secret
 * once, and a failure must not cost the user another one.
 */
@Component({
  selector: 'app-connect-dialog',
  imports: [Button, ExternalLink, ModalFrame, TranslocoPipe, YoutubeLinks],
  templateUrl: './connect-dialog.html',
  styleUrl: './connect-dialog.scss',
})
export class ConnectDialog {
  private readonly dialog = inject(DialogRef);
  private readonly platforms = inject(PlatformsStore);
  private readonly toasts = inject(Toasts);
  private readonly translator = inject(Translator);
  private readonly destroyRef = inject(DestroyRef);
  private readonly injector = inject(Injector);
  private readonly inputs = viewChildren<ElementRef<HTMLInputElement>>('field');
  private readonly sender = viewChild<unknown, ElementRef<HTMLElement>>('sender', {
    read: ElementRef,
  });
  private readonly canceller = viewChild<unknown, ElementRef<HTMLElement>>('canceller', {
    read: ElementRef,
  });
  protected readonly formId = `nsd-connect-${nextId++}`;

  /** Profile that the channel is for: another one may be on screen when the platform answers. */
  readonly memberId = input.required<number>();
  readonly access = input.required<PlatformAccess>();
  /** Name of the channel whose access was lost. */
  readonly channelName = input<string | null>(null);

  protected readonly platform = computed(() => PLATFORMS[this.access().platform]);
  protected readonly usesKnownClient = linkedSignal(() => this.access().clientKnown);
  protected readonly steps = computed(() =>
    this.usesKnownClient() ? [] : (GUIDES[this.access().platform] ?? []),
  );
  protected readonly fields = computed<readonly FieldName[]>(() =>
    this.usesKnownClient() ? [] : FIELDS,
  );
  protected readonly labels = computed<Readonly<Record<FieldName, TranslationKey>>>(() => ({
    clientId: CLIENT_ID_LABEL[this.access().platform] ?? 'connect.fields.clientId',
    clientSecret: 'connect.fields.clientSecret',
  }));
  protected readonly waiting = signal(false);
  protected readonly missing = signal<readonly FieldName[]>([]);
  protected readonly failure = signal<ErrorCode | null>(null);
  /** The user gave up: the answer to come is not a failure. */
  private readonly cancelled = signal(false);

  constructor() {
    this.destroyRef.onDestroy(() => {
      // Closed with Escape, or along with the profile.
      this.cancel();
      this.forget();
    });
  }

  protected close(): void {
    this.dialog.close();
  }

  protected cancel(): void {
    if (this.waiting() && !this.cancelled()) {
      this.cancelled.set(true);
      this.platforms.cancelConnection().catch((error: unknown) => {
        this.toasts.showError(error);
      });
    }
  }

  protected useOtherClient(): void {
    this.usesKnownClient.set(false);
    this.focus(() => this.inputs()[0]);
  }

  protected async submit(event: Event): Promise<void> {
    event.preventDefault();
    if (this.waiting()) {
      return;
    }
    const missing = this.fields().filter((_, index) => this.typed(index) === '');
    this.missing.set(missing);
    this.failure.set(null);
    if (missing[0] !== undefined) {
      const index = this.fields().indexOf(missing[0]);
      this.focus(() => this.inputs()[index]);
      return;
    }
    await this.connect();
  }

  private async connect(): Promise<void> {
    const toasts = this.toasts.ofProfile();
    const { platform } = this.access();
    this.cancelled.set(false);
    this.waiting.set(true);
    this.focus(() => this.canceller());
    try {
      await this.platforms.connect(this.memberId(), platform, this.grant());
      this.forget();
      toasts.success(
        this.translator.translate('connect.connected', { platform: this.platform().name }),
      );
      this.dialog.close(true);
    } catch (error) {
      if (!this.cancelled() && !this.destroyRef.destroyed) {
        this.failure.set(toIpcError(error).code);
      }
    } finally {
      this.waiting.set(false);
      // Only what was refused has to be typed again.
      this.focus(() =>
        this.failure() === 'platformRefused' ? (this.inputs()[0] ?? this.sender()) : this.sender(),
      );
    }
  }

  private grant(): AccessGrant {
    if (this.usesKnownClient()) {
      return { type: 'knownClient' };
    }
    return { type: 'client', clientId: this.typed(0), clientSecret: this.typed(1) };
  }

  private typed(index: number): string {
    return this.inputs()[index]?.nativeElement.value.trim() ?? '';
  }

  private forget(): void {
    for (const { nativeElement } of this.inputs()) {
      nativeElement.value = '';
    }
  }

  /** What had the focus is hidden, or not drawn yet. */
  private focus(element: () => ElementRef<HTMLElement> | undefined): void {
    if (this.destroyRef.destroyed) {
      return;
    }
    afterNextRender({ read: () => element()?.nativeElement.focus() }, { injector: this.injector });
  }
}
