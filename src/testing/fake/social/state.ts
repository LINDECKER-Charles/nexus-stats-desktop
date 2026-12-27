import type { IpcError } from '../../../app/core/ipc/bindings/IpcError';
import type { Platform } from '../../../app/core/ipc/bindings/Platform';
import type { VideoCounts } from '../../../app/core/ipc/bindings/VideoCounts';
import type { VideoDay } from '../../../app/core/ipc/bindings/VideoDay';
import type { Visibility } from '../../../app/core/ipc/bindings/Visibility';
import type { DayValue } from './counters';

export interface FakeChannel {
  readonly platform: Platform;
  readonly name: string;
  readonly url: string;
  /** Oldest first, as every list of this file. */
  followers: DayValue[];
  lastReadAt: string | null;
  lastError: IpcError | null;
  erasedOn: string | null;
}

export interface FakeVideo {
  readonly id: number;
  readonly platform: Platform;
  readonly url: string;
  readonly title: string;
  readonly description: string;
  readonly thumbnailUrl: string | null;
  readonly visibility: Visibility;
  readonly publishedAt: string;
  /** What the platform would answer now. */
  counts: VideoCounts;
  followed: boolean;
  modUids: readonly string[];
  /** Empty when it is not followed. */
  days: VideoDay[];
}

/** What the platforms gave for a profile, and the posts that the user typed. */
export interface SocialState {
  channels: FakeChannel[];
  videos: FakeVideo[];
  /** By uid of the mod. */
  readonly posts: Map<string, DayValue[]>;
}

export function emptySocial(): SocialState {
  return { channels: [], videos: [], posts: new Map() };
}
