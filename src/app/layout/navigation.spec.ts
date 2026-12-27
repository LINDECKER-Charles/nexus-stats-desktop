import {
  MAIN_NAVIGATION,
  navigationItemFor,
  subpageTitle,
  TAB_NAVIGATION,
  tabFor,
} from './navigation';

describe('navigation', () => {
  it('finds the entry owning a URL', () => {
    expect(navigationItemFor('/mods/42?from=summary')?.path).toBe('/mods');
    expect(navigationItemFor('/analytics')?.path).toBe('/analytics');
    expect(navigationItemFor('/settings')?.path).toBe('/settings');
    expect(navigationItemFor('/alerts?mod=42')?.path).toBe('/alerts');
    expect(navigationItemFor('/onboarding')).toBeNull();
    expect(navigationItemFor('/')).toBeNull();
  });

  it('keeps the videos out of the tab bar, under the mods', () => {
    expect(MAIN_NAVIGATION.map((item) => item.path)).toEqual([
      '/dashboard',
      '/mods',
      '/videos',
      '/analytics',
      '/activity',
      '/alerts',
    ]);
    expect(TAB_NAVIGATION.map((item) => item.path)).toEqual([
      '/dashboard',
      '/mods',
      '/analytics',
      '/activity',
      '/alerts',
      '/settings',
    ]);
    expect(tabFor('/videos')).toBe('/mods');
    expect(tabFor('/videos/add')).toBe('/mods');
    expect(tabFor('/mods/42')).toBe('/mods');
    expect(tabFor('/settings')).toBe('/settings');
    expect(tabFor('/welcome')).toBeNull();
  });

  it('names the pages that belong to a list', () => {
    expect(subpageTitle('/mods/posts')).toBe('posts.update');
    expect(subpageTitle('/videos/add')).toBe('videos.add');
    expect(subpageTitle('/videos')).toBeNull();
    expect(subpageTitle('/mods/42')).toBeNull();
  });
});
