import type { ModRef } from '../../core/ipc/bindings/ModRef';
import type { Video } from '../../core/ipc/bindings/Video';

/** Those that left the public list are only offered to the videos that they are linked to. */
export function withLinkedMods(
  mods: readonly ModRef[],
  { mods: linked }: Pick<Video, 'mods'>,
): readonly ModRef[] {
  const left = linked.filter(({ uid }) => !mods.some((mod) => mod.uid === uid));
  return left.length === 0 ? mods : [...left, ...mods];
}
