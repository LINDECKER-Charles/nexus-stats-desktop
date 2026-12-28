import type { TranslationKey } from '../../core/i18n/translation-key';
import type { Platform } from '../../core/ipc/bindings/Platform';
import type { PlatformAccess } from '../../core/ipc/bindings/PlatformAccess';
import { REPOSITORY } from '../../shared/repository/repository';

export interface GuideStep {
  readonly text: TranslationKey;
  /** What to copy as it is, the same in every language. */
  readonly code?: string;
  /** Pages to open. Those without a key have the same name in every language. */
  readonly links?: readonly {
    readonly url: string;
    readonly key?: TranslationKey;
    readonly name?: string;
  }[];
}

const CONSOLE = 'https://console.cloud.google.com';
/** The port changes at each connection. */
export const TIKTOK_REDIRECT_URI = 'http://127.0.0.1:*/callback/';

/** What the user has to do on each platform before the application can read it. */
export const GUIDES: Readonly<Partial<Record<Platform, readonly GuideStep[]>>> = {
  youtube: [
    {
      text: 'connect.youtube.project',
      links: [{ url: `${CONSOLE}/auth/overview/personal`, key: 'connect.links.console' }],
    },
    {
      text: 'connect.youtube.apis',
      links: [
        { url: `${CONSOLE}/apis/library/youtube.googleapis.com`, name: 'YouTube Data API v3' },
        {
          url: `${CONSOLE}/apis/library/youtubeanalytics.googleapis.com`,
          name: 'YouTube Analytics API',
        },
      ],
    },
    { text: 'connect.youtube.paste' },
  ],
  tiktok: [
    {
      text: 'connect.tiktok.app',
      links: [{ url: 'https://developers.tiktok.com/apps', name: 'TikTok for Developers' }],
    },
    {
      text: 'connect.tiktok.sandbox',
      // The details that TikTok asks of an app.
      links: [
        { url: REPOSITORY.license, name: 'LICENSE' },
        { url: REPOSITORY.privacy, name: 'PRIVACY.md' },
        { url: REPOSITORY.source, name: 'GitHub' },
      ],
    },
    { text: 'connect.tiktok.login', code: TIKTOK_REDIRECT_URI },
    { text: 'connect.tiktok.scopes', code: 'user.info.profile, user.info.stats, video.list' },
    { text: 'connect.tiktok.target' },
    { text: 'connect.tiktok.paste' },
  ],
};

/** How each platform names the identifier of the client. */
export const CLIENT_ID_LABEL: Readonly<Partial<Record<Platform, TranslationKey>>> = {
  tiktok: 'connect.fields.clientKey',
};

/** Those that this version reads, and that the user can be guided through. */
export function connectable(accesses: readonly PlatformAccess[]): PlatformAccess[] {
  return accesses.filter(({ platform }) => GUIDES[platform] !== undefined);
}

export function accessTo(
  accesses: readonly PlatformAccess[] | null,
  platform: Platform,
): PlatformAccess | undefined {
  return connectable(accesses ?? []).find((access) => access.platform === platform);
}
