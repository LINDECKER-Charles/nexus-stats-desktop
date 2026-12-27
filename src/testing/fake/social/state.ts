import type { Platform } from '../../../app/core/ipc/bindings/Platform';
import type { VideoDay } from '../../../app/core/ipc/bindings/VideoDay';
import type { TypedNumber } from './counters';

export interface FakeSocialAccount {
  readonly id: number;
  readonly platform: Platform;
  readonly url: string;
  name: string;
  /** Oldest first, as every list of this file. */
  followers: TypedNumber[];
}

export interface FakeVideo {
  readonly id: number;
  readonly platform: Platform;
  readonly url: string;
  title: string;
  thumbnailUrl: string | null;
  publishedOn: string | null;
  accountId: number | null;
  modUids: readonly string[];
  days: VideoDay[];
}

/** What the user typed for a profile. */
export interface SocialState {
  accounts: FakeSocialAccount[];
  videos: FakeVideo[];
  /** By uid of the mod. */
  readonly posts: Map<string, TypedNumber[]>;
  nextId: number;
}

export function emptySocial(): SocialState {
  return { accounts: [], videos: [], posts: new Map(), nextId: 100 };
}
