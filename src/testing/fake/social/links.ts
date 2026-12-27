// The links that the core understands, brought to one form each.

import type { Platform } from '../../../app/core/ipc/bindings/Platform';
import { fail } from '../profiles';

export type LinkKind = 'account' | 'video';

export interface SocialLink {
  readonly platform: Platform;
  readonly kind: LinkKind;
  /** Identifier of the video, or name of the account. */
  readonly externalId: string;
  readonly url: string;
}

type Reader = (path: readonly string[], query: URLSearchParams) => SocialLink | null;

const SHORT_HOSTS: readonly string[] = ['vm.tiktok.com', 'vt.tiktok.com'];
const NAME = /^@[\w.-]+$/;

function video(platform: Platform, externalId: string | null | undefined, url: string) {
  return externalId && /^[\w-]+$/.test(externalId)
    ? ({ platform, kind: 'video', externalId, url: url + externalId } as const)
    : null;
}

function youtubeVideo(id: string | null | undefined): SocialLink | null {
  return id?.length === 11 ? video('youtube', id, 'https://www.youtube.com/watch?v=') : null;
}

function readYoutube(path: readonly string[], query: URLSearchParams): SocialLink | null {
  const [first = '', second] = path;
  if (first === 'watch') {
    return youtubeVideo(query.get('v'));
  }
  if (first === 'shorts' || first === 'live') {
    return youtubeVideo(second);
  }
  const externalId = first === 'channel' && second?.startsWith('UC') ? second : first;
  return externalId !== first || NAME.test(first)
    ? {
        platform: 'youtube',
        kind: 'account',
        externalId,
        url: `https://www.youtube.com/${externalId === first ? first : `channel/${externalId}`}`,
      }
    : null;
}

function readTiktok(path: readonly string[]): SocialLink | null {
  const [name = '', kind, id] = path;
  const url = `https://www.tiktok.com/${name}`;
  // Short links lead to an address without the name of the author.
  if (kind === 'video' && (name === '@' || NAME.test(name))) {
    return video('tiktok', id, `${url}/video/`);
  }
  return NAME.test(name) ? { platform: 'tiktok', kind: 'account', externalId: name, url } : null;
}

function readInstagram(path: readonly string[]): SocialLink | null {
  const [first = '', second] = path;
  if (first === 'reel' || first === 'p') {
    // The same publication opens under both addresses.
    return video('instagram', second, 'https://www.instagram.com/p/');
  }
  return /^[\w.]+$/.test(first)
    ? {
        platform: 'instagram',
        kind: 'account',
        externalId: first,
        url: `https://www.instagram.com/${first}`,
      }
    : null;
}

const READERS: Readonly<Record<string, Reader>> = {
  'youtube.com': readYoutube,
  'youtu.be': ([id]) => youtubeVideo(id),
  'tiktok.com': readTiktok,
  'instagram.com': readInstagram,
};

/** Rejects as the core does when the link does not name what is expected. */
export function readLink(link: string, kind: LinkKind): SocialLink {
  const text = link.trim();
  const address = URL.parse(text.includes('://') ? text : `https://${text}`);
  if (!address || !/^https?:$/.test(address.protocol)) {
    throw fail('unsupportedLink', `not the address of a page: ${link}`);
  }
  const path = address.pathname.split('/').filter((part) => part !== '');
  if (SHORT_HOSTS.includes(address.host)) {
    throw fail('shortLink', `short link: ${link}`);
  }
  const read = READERS[address.host.replace(/^(www|m)\./, '')]?.(path, address.searchParams);
  if (read?.kind !== kind) {
    throw fail('unsupportedLink', `not the link of a known ${kind}: ${link}`);
  }
  return read;
}
