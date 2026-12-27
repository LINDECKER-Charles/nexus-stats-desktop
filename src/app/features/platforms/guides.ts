import type { TranslationKey } from '../../core/i18n/translation-key';
import type { Platform } from '../../core/ipc/bindings/Platform';
import type { PlatformAccess } from '../../core/ipc/bindings/PlatformAccess';

export interface GuideStep {
  readonly text: TranslationKey;
  /** Pages to open. Those without a key have the same name in every language. */
  readonly links?: readonly {
    readonly url: string;
    readonly key?: TranslationKey;
    readonly name?: string;
  }[];
}

const CONSOLE = 'https://console.cloud.google.com';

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
