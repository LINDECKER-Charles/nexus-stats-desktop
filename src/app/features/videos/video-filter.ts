import type { ModRef } from '../../core/ipc/bindings/ModRef';
import type { Platform } from '../../core/ipc/bindings/Platform';
import type { Video } from '../../core/ipc/bindings/Video';
import { searchMods } from '../../core/state/mod-sorting';
import { PLATFORMS } from '../../shared/platform/platforms';

const ORDER = Object.keys(PLATFORMS) as readonly Platform[];

/** Mods that at least one video is about, from A to Z. */
export function modsOf(videos: readonly Video[]): ModRef[] {
  const byUid = new Map(videos.flatMap((video) => video.mods.map((mod) => [mod.uid, mod])));
  return searchMods([...byUid.values()], '');
}

export function platformsOf(videos: readonly Video[]): Platform[] {
  return ORDER.filter((platform) => videos.some((video) => video.platform === platform));
}

/** `null` keeps every mod, or every platform. */
export function filterVideos(
  videos: readonly Video[],
  modUid: string | null,
  platform: Platform | null,
): Video[] {
  return videos.filter(
    (video) =>
      (modUid === null || video.mods.some((mod) => mod.uid === modUid)) &&
      (platform === null || video.platform === platform),
  );
}
