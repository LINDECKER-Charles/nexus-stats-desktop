import { readCount, typedCount } from './read-count';

describe('reading a counter', () => {
  it.each([
    ['0', 0],
    ['12500', 12_500],
    [' 12 500 ', 12_500],
    ['12\u202f500', 12_500],
    ['1\u00a0234\u00a0567', 1_234_567],
    ['12,500', 12_500],
    ['1.234.567', 1_234_567],
    [String(Number.MAX_SAFE_INTEGER), Number.MAX_SAFE_INTEGER],
  ])('reads %j', (text, value) => {
    expect(readCount(text)).toBe(value);
    expect(typedCount(text)).toBe(value);
  });

  it.each([
    '12.5',
    '1,2k',
    '1.2',
    '-4',
    '1,234.567',
    '12 50',
    '1234,567',
    '1e5',
    'many',
    '٣',
    '9'.repeat(17),
  ])('refuses %j', (text) => {
    expect(readCount(text)).toBe('invalid');
    expect(typedCount(text)).toBeNull();
  });

  it('does not take an empty field for zero', () => {
    expect(readCount('  ')).toBe('empty');
    expect(typedCount('')).toBeNull();
  });
});
