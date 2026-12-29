import {
  mdiBell,
  mdiChartLine,
  mdiCog,
  mdiHistory,
  mdiPlayBoxMultiple,
  mdiPuzzle,
  mdiViewDashboard,
} from '@mdi/js';

import type { TranslationKey } from '../core/i18n/translation-key';

export interface NavigationItem {
  readonly path: string;
  readonly label: TranslationKey;
  /** For the tab bar, where space is counted. */
  readonly shortLabel?: TranslationKey;
  readonly icon: string;
  readonly badge?: 'unread';
  /** Entry of the tab bar that leads there, for a screen that has none of its own. */
  readonly tab?: string;
}

export const MAIN_NAVIGATION: readonly NavigationItem[] = [
  { path: '/dashboard', label: 'nav.dashboard', shortLabel: 'nav.home', icon: mdiViewDashboard },
  { path: '/mods', label: 'nav.mods', icon: mdiPuzzle },
  { path: '/videos', label: 'nav.videos', icon: mdiPlayBoxMultiple, tab: '/mods' },
  { path: '/analytics', label: 'nav.analytics', shortLabel: 'nav.stats', icon: mdiChartLine },
  { path: '/activity', label: 'nav.activity', icon: mdiHistory, badge: 'unread' },
  { path: '/alerts', label: 'nav.alerts', icon: mdiBell },
];

export const SETTINGS_NAVIGATION: NavigationItem = {
  path: '/settings',
  label: 'nav.settings',
  icon: mdiCog,
};

const NAVIGATION: readonly NavigationItem[] = [...MAIN_NAVIGATION, SETTINGS_NAVIGATION];

/** A phone has no room for more than six entries. */
export const TAB_NAVIGATION = NAVIGATION.filter((item) => item.tab === undefined);

/** Entry owning a URL: `/mods/42?x=1` belongs to `/mods`. */
export function navigationItemFor(url: string): NavigationItem | null {
  const section = `/${url.split(/[/?#]/)[1] ?? ''}`;
  return NAVIGATION.find((item) => item.path === section) ?? null;
}

/** Path of the tab to highlight. */
export function tabFor(url: string): string | null {
  const item = navigationItemFor(url);
  return item?.tab ?? item?.path ?? null;
}

const SUBPAGES: Readonly<Record<string, TranslationKey>> = {
  '/mods/posts': 'posts.update',
  '/videos/add': 'videos.add',
};

/** Title of a page below the one of an entry, other than a mod or a video. */
export function subpageTitle(url: string): TranslationKey | null {
  const path = url.replace(/[?#].*$/, '');
  return SUBPAGES[path] ?? null;
}
