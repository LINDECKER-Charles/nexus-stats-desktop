import { mdiCommentMultiple, mdiEye, mdiThumbUp } from '@mdi/js';

import type { VideoCounter } from '../../core/ipc/bindings/VideoCounter';

/** In the order of every screen. */
export const VIDEO_COUNTERS: readonly VideoCounter[] = ['views', 'likes', 'comments'];

export const COUNTER_ICONS: Readonly<Record<VideoCounter, string>> = {
  views: mdiEye,
  likes: mdiThumbUp,
  comments: mdiCommentMultiple,
};
