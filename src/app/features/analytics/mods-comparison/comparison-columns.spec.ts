import type { ModAnalytics } from '../../../core/ipc/bindings/ModAnalytics';
import { sortRows } from './comparison-columns';

const row = (name: string, downloadsGained: number | null) =>
  ({ mod: { name }, downloadsGained }) as ModAnalytics;

describe('sortRows', () => {
  const rows = [row('b', null), row('c', -2), row('a', 5), row('d', 5)];
  const names = (sorted: ModAnalytics[]) => sorted.map((item) => item.mod.name).join('');

  it('goes from the highest, with unknown values last', () => {
    expect(names(sortRows(rows, 'downloadsGained'))).toBe('adcb');
  });

  it('reads names from A to Z', () => {
    expect(names(sortRows(rows, 'name'))).toBe('abcd');
  });
});
