import { mdiInstagram, mdiYoutube } from '@mdi/js';

import type { Platform } from '../../core/ipc/bindings/Platform';

/** Names are the same in every language. */
export const PLATFORMS: Readonly<
  Record<Platform, { readonly name: string; readonly icon: string }>
> = {
  youtube: { name: 'YouTube', icon: mdiYoutube },
  tiktok: {
    name: 'TikTok',
    icon: 'M13 2H17A6 6 0 0 0 23 8V12A10 10 0 0 1 17 10V16A7.5 7.5 0 1 1 10.5 8.57V12.65A3.5 3.5 0 1 0 13 16Z',
  },
  instagram: { name: 'Instagram', icon: mdiInstagram },
};
