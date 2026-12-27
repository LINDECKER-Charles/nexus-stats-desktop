// Addresses that only exist for one profile: the others do not have this mod, and number their
// videos on their own.

/** Uid of the mod displayed at `/mods/:uid`. */
export function modUidIn(url: string): string | null {
  const segment = /^\/mods\/([^/?#]+)/.exec(url)?.[1] ?? null;
  return segment === 'posts' ? null : segment;
}

/** Id of the video displayed at `/videos/:id`. */
export function videoIdIn(url: string): number | null {
  const segment = /^\/videos\/(\d+)(?=[/?#]|$)/.exec(url)?.[1];
  return segment === undefined ? null : Number(segment);
}

/** The closest address that means something for every profile. */
export function sharedUrl(url: string): string {
  if (modUidIn(url) !== null) {
    return '/mods';
  }
  return videoIdIn(url) === null ? url : '/videos';
}
