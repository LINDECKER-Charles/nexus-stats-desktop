// Alerts about the videos, in the activity feed and among the rules.

import type { ActivityKind } from '../../../app/core/ipc/bindings/ActivityKind';
import type { ActivitySubject } from '../../../app/core/ipc/bindings/ActivitySubject';
import type { AlertTrigger } from '../../../app/core/ipc/bindings/AlertTrigger';
import type { VideoCounter } from '../../../app/core/ipc/bindings/VideoCounter';
import { readingOf } from './counters';
import type { FakeVideo, SocialState } from './state';
import { refOf } from './videos';

export type ActivityEntry = { occurredAt: string; kind: ActivityKind } & ActivitySubject;

function alert(
  video: FakeVideo,
  hours: number,
  counter: VideoCounter,
  trigger: AlertTrigger,
  now: Date,
) {
  const reading = readingOf(
    video.days.flatMap(({ day, totals }) => {
      const value = totals[counter];
      return value === null ? [] : [{ day, value }];
    }),
  );
  if (!reading?.previous) {
    return [];
  }
  const occurredAt = new Date(now.getTime() - hours * 3_600_000).toISOString();
  const { value, previous } = reading;
  const kind: ActivityKind = { type: 'videoAlertTriggered', trigger, value, previous };
  return [{ occurredAt, kind, video: refOf(video) }];
}

/** At most one alert of each kind, about the videos followed for some time. */
export function videoAlerts({ videos }: SocialState, now: Date): ActivityEntry[] {
  const [first, second, third] = videos.filter(({ days }) => days.length > 1);
  return [
    ...(first
      ? alert(first, 2, 'comments', { type: 'videoActivity', counter: 'comments' }, now)
      : []),
    ...(second ? alert(second, 9, 'views', { type: 'videoMilestone', counter: 'views' }, now) : []),
    ...(third
      ? alert(
          third,
          30,
          'views',
          { type: 'videoTotalReached', counter: 'views', value: 20_000 },
          now,
        )
      : []),
  ];
}
