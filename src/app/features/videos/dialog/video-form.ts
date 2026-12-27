import type { ErrorCode } from '../../../core/ipc/bindings/ErrorCode';
import type { ModRef } from '../../../core/ipc/bindings/ModRef';
import type { Video } from '../../../core/ipc/bindings/Video';
import type { VideoDraft } from '../../../core/ipc/bindings/VideoDraft';
import { readCount, typedCount } from '../../../shared/typed-figure/read-count';
import { VIDEO_COUNTERS, type VideoCounter } from '../counters';

/** What is in the fields, as typed. */
export interface VideoForm {
  readonly link: string;
  readonly title: string;
  readonly thumbnailUrl: string | null;
  readonly modUids: ReadonlySet<string>;
  readonly accountId: number | null;
  readonly publishedOn: string;
  readonly counts: Readonly<Record<VideoCounter, string>>;
}

export const NO_COUNTS: VideoForm['counts'] = { views: '', likes: '', comments: '' };

export function newVideoForm(modUid: string | null): VideoForm {
  return {
    link: '',
    title: '',
    thumbnailUrl: null,
    modUids: new Set(modUid === null ? [] : [modUid]),
    accountId: null,
    publishedOn: '',
    counts: NO_COUNTS,
  };
}

/** @param modUid mod to add to those of the video. */
export function videoFormOf(video: Video, modUid: string | null = null): VideoForm {
  return {
    link: video.url,
    title: video.title,
    thumbnailUrl: video.thumbnailUrl,
    modUids: new Set([...video.mods.map((mod) => mod.uid), ...(modUid === null ? [] : [modUid])]),
    accountId: video.accountId,
    publishedOn: video.publishedOn ?? '',
    counts: NO_COUNTS,
  };
}

/** Those of the video included: some may have left the public list. */
export function withModsOf(video: Video | null, listed: readonly ModRef[]): readonly ModRef[] {
  const uids = new Set(listed.map((mod) => mod.uid));
  return [...(video?.mods ?? []).filter((mod) => !uids.has(mod.uid)), ...listed];
}

export function hasInvalidCount(form: VideoForm): boolean {
  return VIDEO_COUNTERS.some((counter) => readCount(form.counts[counter]) === 'invalid');
}

/** To be called once every field is right. */
export function draftOf(form: VideoForm, accountId: number | null): VideoDraft {
  return {
    url: form.link.trim(),
    title: form.title.trim(),
    thumbnailUrl: form.thumbnailUrl,
    publishedOn: form.publishedOn || null,
    accountId,
    modUids: [...form.modUids],
    counts: {
      views: typedCount(form.counts.views),
      likes: typedCount(form.counts.likes),
      comments: typedCount(form.counts.comments),
    },
  };
}

/** `null` when the failure is not about the link. */
export function linkErrorKey(code: ErrorCode | null) {
  switch (code) {
    case 'shortLink':
      return 'videos.form.short';
    case 'unsupportedLink':
      return 'videos.form.unsupported';
    case 'alreadyExists':
      return 'videos.form.exists';
    default:
      return null;
  }
}
