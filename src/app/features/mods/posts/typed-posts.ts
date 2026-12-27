import { computed, inject, Injectable, signal } from '@angular/core';

import type { ErrorCode } from '../../../core/ipc/bindings/ErrorCode';
import { toIpcError } from '../../../core/ipc/ipc-error';
import { ModsStore } from '../../../core/state/mods.store';
import { readCount, typedCount } from '../../../shared/typed-figure/read-count';

/**
 * Numbers typed and not saved yet, by uid of the mod. Kept apart from the store, which reloads at
 * any time: what is typed must survive it.
 */
@Injectable()
export class TypedPosts {
  private readonly mods = inject(ModsStore);
  private readonly texts = signal<Readonly<Record<string, string>>>({});
  private readonly inFlight = signal(false);

  readonly saving = this.inFlight.asReadonly();

  /** In the order of the screen. */
  private readonly uids = computed(() => (this.mods.data() ?? []).map(({ uid }) => uid));
  readonly count = computed(
    () => this.uids().filter((uid) => readCount(this.text(uid)) !== 'empty').length,
  );

  text(uid: string): string {
    return this.texts()[uid] ?? '';
  }

  type(uid: string, text: string): void {
    this.texts.update((texts) => ({ ...texts, [uid]: text }));
  }

  clear(): void {
    this.texts.set({});
  }

  /** Uid of the first mod whose number cannot be read. */
  firstInvalid(): string | null {
    return this.uids().find((uid) => readCount(this.text(uid)) === 'invalid') ?? null;
  }

  /** To be called once every number is right. What could not be saved stays typed. */
  async save(memberId: number): Promise<ErrorCode | null> {
    const readings = this.uids().flatMap((modUid) => {
      const posts = typedCount(this.text(modUid));
      return posts === null ? [] : [{ modUid, posts }];
    });
    this.inFlight.set(true);
    try {
      await this.mods.recordPosts(memberId, readings);
      this.clear();
      return null;
    } catch (error) {
      return toIpcError(error).code;
    } finally {
      this.inFlight.set(false);
    }
  }
}
