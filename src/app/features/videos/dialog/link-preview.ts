import { computed, DestroyRef, inject, Injectable, signal } from '@angular/core';

import type { ErrorCode } from '../../../core/ipc/bindings/ErrorCode';
import type { VideoPreview } from '../../../core/ipc/bindings/VideoPreview';
import { toIpcError } from '../../../core/ipc/ipc-error';
import { SocialCommands } from '../../../core/state/social-commands';

/** Long enough for a link typed by hand not to be judged at each key. */
const SETTLE_MS = 400;

interface Answer {
  readonly preview: VideoPreview | null;
  readonly failure: ErrorCode | null;
}

/** What the link in the form leads to. Only the answer about the last link counts. */
@Injectable()
export class LinkPreview {
  private readonly commands = inject(SocialCommands);
  private readonly answer = signal<Answer | null>(null);
  private readonly pending = signal(false);
  private timer: ReturnType<typeof setTimeout> | undefined;
  private asked: string | null = null;
  private request: Promise<VideoPreview | null> = Promise.resolve(null);

  readonly looking = this.pending.asReadonly();
  readonly preview = computed(() => this.answer()?.preview ?? null);
  readonly failure = computed(() => this.answer()?.failure ?? null);

  constructor() {
    inject(DestroyRef).onDestroy(() => {
      this.forget();
    });
  }

  forget(): void {
    clearTimeout(this.timer);
    this.asked = null;
    this.pending.set(false);
    this.answer.set(null);
  }

  /** Looks once the user has stopped typing. */
  schedule(memberId: number, link: string, then: (preview: VideoPreview) => void): void {
    this.forget();
    this.timer = setTimeout(() => {
      void this.look(memberId, link, then);
    }, SETTLE_MS);
  }

  /** @returns `null` when there is nothing to tell, or when the link changed meanwhile. */
  look(
    memberId: number,
    link: string,
    then: (preview: VideoPreview) => void,
  ): Promise<VideoPreview | null> {
    clearTimeout(this.timer);
    const text = link.trim();
    if (text !== '' && this.asked !== text) {
      this.asked = text;
      this.pending.set(true);
      this.request = this.ask(memberId, text).then((preview) => {
        if (preview) {
          then(preview);
        }
        return preview;
      });
    }
    return this.request;
  }

  private async ask(memberId: number, link: string): Promise<VideoPreview | null> {
    let answer: Answer;
    try {
      answer = { preview: await this.commands.previewVideo(memberId, link), failure: null };
    } catch (error) {
      answer = { preview: null, failure: toIpcError(error).code };
    }
    if (this.asked !== link) {
      return null;
    }
    this.pending.set(false);
    this.answer.set(answer);
    return answer.preview;
  }
}
