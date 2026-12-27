import type { VideoCounts } from '../../core/ipc/bindings/VideoCounts';

export type VideoCounter = keyof VideoCounts;

/** In the order of the screens. */
export const VIDEO_COUNTERS = [
  'views',
  'likes',
  'comments',
] as const satisfies readonly VideoCounter[];
