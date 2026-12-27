import { fakeApi, FIRST_PROFILE } from '../provide-fake-api';

const now = () => new Date(2026, 2, 10, 15);

describe('gains of the invented account', () => {
  it('are the same on the dashboard and in the analytics', async () => {
    const api = fakeApi({ now });
    await api.syncNow(FIRST_PROFILE);
    const { accountHistory, today } = await api.dashboard(FIRST_PROFILE);
    const { series } = await api.analytics(FIRST_PROFILE, {
      period: { type: 'days', count: 30 },
      scope: { type: 'all' },
    });
    const analysed = series[0]?.points.map(({ range, kudos, profileViews }) => [
      range.first,
      kudos.gained,
      profileViews.gained,
    ]);
    const shown = accountHistory.map(({ day, gains }) => [
      day,
      gains?.kudos ?? null,
      gains?.profileViews ?? null,
    ]);
    expect(shown).toEqual(analysed);
    expect(accountHistory.at(-1)?.gains).toEqual(today.accountGains);
    expect(accountHistory.some(({ gains }) => gains === null)).toBe(true);
    expect(accountHistory.some(({ gains }) => gains !== null && gains.since !== null)).toBe(true);
  });

  it('are not known on the first day', async () => {
    const api = fakeApi({ now, scenario: 'first-day' });
    const { today } = await api.dashboard(FIRST_PROFILE);
    expect(today.accountGains).toBeNull();
  });
});
