import { nextIndex } from './list-navigation';

const labels = ['Downloads', 'Endorsements', 'Name', 'Newest'];

describe('nextIndex', () => {
  it('moves without leaving the list', () => {
    expect(nextIndex('ArrowDown', 0, labels)).toBe(1);
    expect(nextIndex('ArrowDown', 3, labels)).toBe(3);
    expect(nextIndex('ArrowUp', 0, labels)).toBe(0);
    expect(nextIndex('End', 0, labels)).toBe(3);
    expect(nextIndex('Home', 3, labels)).toBe(0);
  });

  it('cycles through the options sharing a first letter', () => {
    expect(nextIndex('n', 0, labels)).toBe(2);
    expect(nextIndex('N', 2, labels)).toBe(3);
    expect(nextIndex('n', 3, labels)).toBe(2);
  });

  it('ignores other keys', () => {
    expect(nextIndex('Tab', 0, labels)).toBeNull();
    expect(nextIndex(' ', 0, labels)).toBeNull();
    expect(nextIndex('z', 0, labels)).toBeNull();
    expect(nextIndex('ArrowDown', 0, [])).toBeNull();
  });
});
