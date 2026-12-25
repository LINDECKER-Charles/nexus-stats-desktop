import type { ActivityItem } from '../../core/ipc/bindings/ActivityItem';
import { groupByDay } from './group-by-day';

function item(id: number, at: Date): ActivityItem {
  const mod = {
    uid: '1',
    name: 'Mod',
    gameName: 'Game',
    url: '',
    thumbnailUrl: null,
    adultContent: false,
  };
  return { id, occurredAt: at.toISOString(), read: true, mod, kind: { type: 'modPublished' } };
}

describe('activity by day', () => {
  it('cuts at local midnight and names the last two days', () => {
    const days = groupByDay(
      [
        item(5, new Date(2026, 2, 1, 0, 5)),
        item(4, new Date(2026, 1, 28, 23, 55)),
        item(3, new Date(2026, 1, 28, 0, 0)),
        item(2, new Date(2026, 1, 27, 12, 0)),
        item(1, new Date(2025, 2, 1, 12, 0)),
      ],
      '2026-03-01',
    );
    expect(days.map(({ day, name, items }) => [day, name, items.map(({ id }) => id)])).toEqual([
      ['2026-03-01', 'today', [5]],
      ['2026-02-28', 'yesterday', [4, 3]],
      ['2026-02-27', null, [2]],
      ['2025-03-01', null, [1]],
    ]);
  });

  it('has no day without activity', () => {
    expect(groupByDay([], '2026-03-01')).toEqual([]);
  });
});
