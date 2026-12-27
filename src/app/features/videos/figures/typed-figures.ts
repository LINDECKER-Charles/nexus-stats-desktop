import { computed, inject, Injectable, signal } from '@angular/core';

import type { ErrorCode } from '../../../core/ipc/bindings/ErrorCode';
import type { ModPostsReading } from '../../../core/ipc/bindings/ModPostsReading';
import type { VideoReading } from '../../../core/ipc/bindings/VideoReading';
import { toIpcError } from '../../../core/ipc/ipc-error';
import { ModsStore } from '../../../core/state/mods.store';
import { SocialStore } from '../../../core/state/social.store';
import { SocialCommands } from '../../../core/state/social-commands';
import { readCount, typedCount } from '../../../shared/typed-figure/read-count';
import { VIDEO_COUNTERS, type VideoCounter } from '../counters';

export type FigureKind = 'videos' | 'mods';

/** By key of a field. */
type Texts = Readonly<Record<string, string>>;

export interface SaveFailures {
  readonly videos: ErrorCode | null;
  readonly mods: ErrorCode | null;
}

export const NO_FAILURE: SaveFailures = { videos: null, mods: null };

export function videoKey(videoId: number, counter: VideoCounter): string {
  return `${videoId}-${counter}`;
}

/**
 * Numbers typed and not saved yet. Kept apart from the stores, which reload at any time: what is
 * typed must survive it.
 */
@Injectable()
export class TypedFigures {
  private readonly commands = inject(SocialCommands);
  private readonly social = inject(SocialStore);
  private readonly mods = inject(ModsStore);
  private readonly videoTexts = signal<Texts>({});
  private readonly postTexts = signal<Texts>({});
  private readonly inFlight = signal(false);

  readonly saving = this.inFlight.asReadonly();

  /** Keys of the fields on screen, in their order. */
  private readonly videoKeys = computed(() =>
    (this.social.data()?.videos ?? []).flatMap(({ id }) =>
      VIDEO_COUNTERS.map((counter) => videoKey(id, counter)),
    ),
  );
  private readonly modKeys = computed(() => (this.mods.data() ?? []).map((mod) => mod.uid));
  readonly count = computed(
    () =>
      [
        ...this.videoKeys().map((key) => this.text('videos', key)),
        ...this.modKeys().map((key) => this.text('mods', key)),
      ].filter((text) => readCount(text) !== 'empty').length,
  );

  text(kind: FigureKind, key: string): string {
    return this.textsOf(kind)()[key] ?? '';
  }

  type(kind: FigureKind, key: string, text: string): void {
    this.textsOf(kind).update((texts) => ({ ...texts, [key]: text }));
  }

  clear(): void {
    this.videoTexts.set({});
    this.postTexts.set({});
  }

  /** The first field that cannot be read, the given tab first. */
  firstInvalid(shown: FigureKind): { kind: FigureKind; key: string } | null {
    const kinds: FigureKind[] = shown === 'videos' ? ['videos', 'mods'] : ['mods', 'videos'];
    for (const kind of kinds) {
      const keys = kind === 'videos' ? this.videoKeys() : this.modKeys();
      const key = keys.find((item) => readCount(this.text(kind, item)) === 'invalid');
      if (key !== undefined) {
        return { kind, key };
      }
    }
    return null;
  }

  /** What was saved is emptied, the rest stays typed. To be called once every field is right. */
  async save(memberId: number): Promise<SaveFailures> {
    const videos = this.videoReadings();
    const posts = this.postReadings();
    this.inFlight.set(true);
    try {
      const [videosFailure, modsFailure] = await Promise.all([
        videos.length === 0
          ? null
          : this.send('videos', () => this.commands.recordVideoStats(memberId, videos)),
        posts.length === 0
          ? null
          : this.send('mods', () => this.commands.recordModPosts(memberId, posts)),
      ]);
      return { videos: videosFailure, mods: modsFailure };
    } finally {
      this.inFlight.set(false);
    }
  }

  private async send(kind: FigureKind, command: () => Promise<void>): Promise<ErrorCode | null> {
    try {
      await command();
      this.textsOf(kind).set({});
      return null;
    } catch (error) {
      return toIpcError(error).code;
    }
  }

  private videoReadings(): VideoReading[] {
    const numberOf = (id: number, counter: VideoCounter) =>
      typedCount(this.text('videos', videoKey(id, counter)));
    return (this.social.data()?.videos ?? [])
      .map(({ id }) => ({
        videoId: id,
        counts: {
          views: numberOf(id, 'views'),
          likes: numberOf(id, 'likes'),
          comments: numberOf(id, 'comments'),
        },
      }))
      .filter(({ counts }) => VIDEO_COUNTERS.some((counter) => counts[counter] !== null));
  }

  private postReadings(): ModPostsReading[] {
    return this.modKeys().flatMap((modUid) => {
      const posts = typedCount(this.text('mods', modUid));
      return posts === null ? [] : [{ modUid, posts }];
    });
  }

  private textsOf(kind: FigureKind) {
    return kind === 'videos' ? this.videoTexts : this.postTexts;
  }
}
