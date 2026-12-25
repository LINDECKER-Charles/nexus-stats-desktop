import { dayNavigation } from './day-navigation';

const bounds = { firstDay: '2026-02-27', lastDay: '2026-03-02' };

describe('dayNavigation', () => {
  it('goes both ways between the bounds', () => {
    expect(dayNavigation('2026-03-01', bounds)).toEqual({
      previous: '2026-02-28',
      next: '2026-03-02',
      latest: '2026-03-02',
    });
  });

  it('stops at the bounds', () => {
    expect(dayNavigation('2026-03-02', bounds)).toEqual({
      previous: '2026-03-01',
      next: null,
      latest: null,
    });
    expect(dayNavigation('2026-02-27', bounds).previous).toBeNull();
  });
});
