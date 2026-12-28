import { mount, textOf } from '../../../../testing/mount';
import { fakeApi, FIRST_PROFILE } from '../../../../testing/provide-fake-api';
import type { AccountGains } from '../../../core/ipc/bindings/AccountGains';
import { AccountHero } from './account-hero';

const api = fakeApi({ now: () => new Date(2026, 2, 10, 15) });

async function tiles(accountGains: AccountGains | null): Promise<string[]> {
  const { account, totals, today } = await api.dashboard(FIRST_PROFILE);
  const inputs = { account, totals, today: { ...today, accountGains } };
  const { root } = await mount(AccountHero, inputs, api);
  return [...root.querySelectorAll('app-stat-tile')].map(textOf);
}

describe('AccountHero', () => {
  it.each([
    ['banned', 'Banned'],
    ['deleted', 'Deleted'],
    ['notBanned', 'Not banned'],
    [undefined, 'Unknown status'],
  ] as const)('shows the Nexus status %s beside the name', async (nexusStatus, label) => {
    const { account, totals, today } = await api.dashboard(FIRST_PROFILE);
    const profile = { ...account, nexusStatus };
    const { root } = await mount(AccountHero, { account: profile, totals, today }, api);
    expect(textOf(root.querySelector('app-nexus-status'))).toBe('Nexus Mods · ' + label);
  });

  it('shows what today added to the kudos and the profile views', async () => {
    const shown = await tiles({ kudos: -1, profileViews: 1_204, since: null });
    expect(shown[3]).toMatch(/^Kudos 312 [-−]1 today$/);
    expect(shown[4]).toBe('Profile views 14,876 +1,204 today');
  });

  it('only shows the totals when the gain is not known', async () => {
    const shown = await tiles(null);
    expect(shown.slice(3)).toEqual(['Kudos 312', 'Profile views 14,876']);
  });
});
