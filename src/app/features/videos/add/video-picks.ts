import { computed, inject, Injectable, signal } from '@angular/core';

import type { ErrorCode } from '../../../core/ipc/bindings/ErrorCode';
import type { ModRef } from '../../../core/ipc/bindings/ModRef';
import type { Video } from '../../../core/ipc/bindings/Video';
import { toIpcError } from '../../../core/ipc/ipc-error';
import { ModsStore } from '../../../core/state/mods.store';
import { VideoCommands } from '../../../core/state/video-commands';
import { VideoLibraryStore } from '../../../core/state/video-library.store';
import { withLinkedMods } from '../linkable-mods';

export interface LinkedMod {
  readonly mod: ModRef;
  /** Found by the application in the texts of the video, to be checked by the user. */
  readonly suggested: boolean;
}

/** A picked video and the mods that it will be linked to. */
export interface PickedLine {
  readonly video: Video;
  readonly mods: readonly LinkedMod[];
  readonly uids: ReadonlySet<string>;
}

function withAll<T>(set: ReadonlySet<T>, items: readonly T[], present: boolean): ReadonlySet<T> {
  const next = new Set(set);
  for (const item of items) {
    if (present) {
      next.add(item);
    } else {
      next.delete(item);
    }
  }
  return next;
}

/**
 * Videos picked and the mods given to them, until they are followed. Kept apart from the library,
 * which reloads at any time: a video that left it, or that is followed by now, is simply forgotten.
 */
@Injectable()
export class VideoPicks {
  private readonly library = inject(VideoLibraryStore);
  private readonly tracked = inject(ModsStore);
  private readonly commands = inject(VideoCommands);

  private readonly pickedIds = signal<ReadonlySet<number>>(new Set());
  private readonly tickedIds = signal<ReadonlySet<number>>(new Set());
  /** Uids by video, once the user changed what is suggested. */
  private readonly chosen = signal<ReadonlyMap<number, ReadonlySet<string>>>(new Map());
  private readonly inFlight = signal(false);

  readonly saving = this.inFlight.asReadonly();
  /** `null` as long as the library is not known. */
  readonly candidates = computed(
    () => this.library.data()?.filter(({ followed }) => !followed) ?? null,
  );
  readonly mods = computed(() => {
    const suggested = (this.candidates() ?? []).flatMap((video) => video.suggestedMods);
    const unique = [...new Map(suggested.map((mod) => [mod.uid, mod])).values()];
    return withLinkedMods(this.tracked.data() ?? [], { mods: unique });
  });
  private readonly byUid = computed(() => new Map(this.mods().map((mod) => [mod.uid, mod])));

  readonly lines = computed<PickedLine[]>(() =>
    (this.candidates() ?? [])
      .filter(({ id }) => this.pickedIds().has(id))
      .map((video) => this.lineOf(video)),
  );
  readonly withoutMod = computed(() => this.lines().filter(({ mods }) => mods.length === 0).length);
  readonly ticked = computed(() =>
    this.lines().filter(({ video }) => this.tickedIds().has(video.id)),
  );
  /** Uids that every ticked line has. */
  readonly common = computed<ReadonlySet<string>>(() => {
    const [first, ...others] = this.ticked();
    return new Set(
      [...(first?.uids ?? [])].filter((uid) => others.every(({ uids }) => uids.has(uid))),
    );
  });

  isPicked(id: number): boolean {
    return this.pickedIds().has(id);
  }

  isTicked(id: number): boolean {
    return this.tickedIds().has(id);
  }

  pick(ids: readonly number[], picked: boolean): void {
    this.pickedIds.update((current) => withAll(current, ids, picked));
    if (!picked) {
      this.tick(ids, false);
    }
  }

  tick(ids: readonly number[], ticked: boolean): void {
    this.tickedIds.update((current) => withAll(current, ids, ticked));
  }

  tickWithoutMod(): void {
    const without = this.lines().filter(({ mods }) => mods.length === 0);
    this.tickedIds.set(new Set(without.map(({ video }) => video.id)));
  }

  link(id: number, uids: ReadonlySet<string>): void {
    this.chosen.update((chosen) => new Map(chosen).set(id, uids));
  }

  /** Gives to every ticked line what was added to the common mods, and takes what was removed. */
  linkTicked(uids: ReadonlySet<string>): void {
    const common = this.common();
    const given = [...uids].filter((uid) => !common.has(uid));
    const taken = [...common].filter((uid) => !uids.has(uid));
    for (const line of this.ticked()) {
      this.link(line.video.id, withAll(withAll(line.uids, given, true), taken, false));
    }
  }

  clear(): void {
    this.pickedIds.set(new Set());
    this.tickedIds.set(new Set());
    this.chosen.set(new Map());
  }

  /** Follows every picked video, or none: what could not be saved stays as it is. */
  async save(memberId: number): Promise<ErrorCode | null> {
    const links = this.lines().map(({ video, uids }) => ({
      videoId: video.id,
      modUids: [...uids],
    }));
    this.inFlight.set(true);
    try {
      await this.commands.follow(memberId, links);
      this.clear();
      return null;
    } catch (error) {
      return toIpcError(error).code;
    } finally {
      this.inFlight.set(false);
    }
  }

  private lineOf(video: Video): PickedLine {
    const suggested = new Set(video.suggestedMods.map(({ uid }) => uid));
    const uids = this.chosen().get(video.id) ?? suggested;
    const mods = [...uids].flatMap((uid) => {
      const mod = this.byUid().get(uid);
      return mod ? [{ mod, suggested: suggested.has(uid) }] : [];
    });
    return { video, mods, uids };
  }
}
