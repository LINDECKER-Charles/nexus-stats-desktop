import { modUidIn, navigationItemFor } from './navigation';

describe('navigation', () => {
  it('finds the entry owning a URL', () => {
    expect(navigationItemFor('/mods/42?from=summary')?.path).toBe('/mods');
    expect(navigationItemFor('/analytics')?.path).toBe('/analytics');
    expect(navigationItemFor('/settings')?.path).toBe('/settings');
    expect(navigationItemFor('/alerts?mod=42')?.path).toBe('/alerts');
    expect(navigationItemFor('/onboarding')).toBeNull();
    expect(navigationItemFor('/')).toBeNull();
  });

  it('reads the mod of a detail URL', () => {
    expect(modUidIn('/mods/7021474836480005?x=1')).toBe('7021474836480005');
    expect(modUidIn('/mods')).toBeNull();
    expect(modUidIn('/alerts?mod=42')).toBeNull();
  });
});
