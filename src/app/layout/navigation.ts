import { mdiBell, mdiChartLine, mdiCog, mdiHistory, mdiPuzzle, mdiViewDashboard } from '@mdi/js';

import type { TranslationKey } from '../core/i18n/translation-key';

export interface NavigationItem {
  readonly path: string;
  readonly label: TranslationKey;
  /** For the tab bar, where space is counted. */
  readonly shortLabel?: TranslationKey;
  readonly icon: string;
  readonly badge?: 'unread';
}

export const MAIN_NAVIGATION: readonly NavigationItem[] = [
  { path: '/dashboard', label: 'nav.dashboard', shortLabel: 'nav.home', icon: mdiViewDashboard },
  { path: '/mods', label: 'nav.mods', icon: mdiPuzzle },
  { path: '/analytics', label: 'nav.analytics', icon: mdiChartLine },
  { path: '/activity', label: 'nav.activity', icon: mdiHistory, badge: 'unread' },
  { path: '/alerts', label: 'nav.alerts', icon: mdiBell },
];

export const SETTINGS_NAVIGATION: NavigationItem = {
  path: '/settings',
  label: 'nav.settings',
  icon: mdiCog,
};

/** Entry owning a URL: `/mods/42?x=1` belongs to `/mods`. */
export function navigationItemFor(url: string): NavigationItem | null {
  const section = `/${url.split(/[/?#]/)[1] ?? ''}`;
  return [...MAIN_NAVIGATION, SETTINGS_NAVIGATION].find((item) => item.path === section) ?? null;
}

/** Uid of the mod displayed at `/mods/:uid`. */
export function modUidIn(url: string): string | null {
  return /^\/mods\/([^/?#]+)/.exec(url)?.[1] ?? null;
}
