import { mdiInstagram, mdiMusicNote, mdiYoutube } from '@mdi/js';

import type { Platform } from '../../core/ipc/bindings/Platform';

/** Names are the same in every language. There is no icon of TikTok in the set. */
export const PLATFORMS: Readonly<
  Record<Platform, { readonly name: string; readonly icon: string }>
> = {
  youtube: { name: 'YouTube', icon: mdiYoutube },
  tiktok: { name: 'TikTok', icon: mdiMusicNote },
  instagram: { name: 'Instagram', icon: mdiInstagram },
};
