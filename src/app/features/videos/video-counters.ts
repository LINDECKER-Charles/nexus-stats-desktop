import { mdiCommentMultiple, mdiEye, mdiThumbUp } from '@mdi/js';

import type { VideoCounter } from '../../core/ipc/bindings/VideoCounter';
import type { VideoFigures } from '../../core/ipc/bindings/VideoFigures';
import type { MissingFigure } from '../../shared/read-figure/read-figure';

/** In the order of every screen. */
export const VIDEO_COUNTERS: readonly VideoCounter[] = ['views', 'likes', 'comments'];

export const COUNTER_ICONS: Readonly<Record<VideoCounter, string>> = {
  views: mdiEye,
  likes: mdiThumbUp,
  comments: mdiCommentMultiple,
};

/** What to say of the counters that `figures` lacks. */
export function missingFigure(figures: VideoFigures): MissingFigure {
  return VIDEO_COUNTERS.some((counter) => figures[counter] !== null) ? 'unknown' : 'noFigure';
}
