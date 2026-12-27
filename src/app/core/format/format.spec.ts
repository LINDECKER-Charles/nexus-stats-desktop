import {
  formatHour,
  formatLongDate,
  formatNearDate,
  formatRelative,
  formatTime,
  formatWeekday,
} from './date-format';
import { addDays, parseLocalDay, toLocalDay } from './local-day';
import {
  formatCompact,
  formatDecimal,
  formatGain,
  formatNumber,
  formatPercent,
} from './number-format';

// Intl separates groups and units with non-breaking spaces.
const plain = (text: string) => text.replace(/\s/g, ' ');

describe('numbers', () => {
  it('writes full numbers in the locale', () => {
    expect(formatNumber(1_234_567, 'en-US')).toBe('1,234,567');
    expect(plain(formatNumber(1_234_567, 'fr-FR'))).toBe('1 234 567');
  });

  it.each([
    [999, '999'],
    [1_234, '1.2k'],
    [12_345, '12.3k'],
    [425_249, '425.2k'],
    [484_000, '484k'],
    [999_940, '999.9k'],
    [999_999, '1m'],
    [28_976_412, '29m'],
    [2_500_000_000, '2.5b'],
  ])('compacts %d as %s', (value, expected) => {
    expect(formatCompact(value, 'en-US')).toBe(expected);
  });

  it('uses the decimal separator of the language in compact numbers', () => {
    expect(formatCompact(5_210, 'fr-FR')).toBe('5,2k');
  });

  it('signs gains', () => {
    expect(formatGain(12, 'en-US')).toBe('+12');
    expect(formatGain(0, 'fr-FR')).toBe('0');
    expect(formatGain(-3, 'en-US')).toBe('-3');
  });
});

describe('ratios and averages', () => {
  it('keeps as many decimals as the size of a ratio deserves', () => {
    expect(formatPercent(0.0123, 'en-US')).toBe('1.23%');
    expect(formatPercent(0.4567, 'en-US')).toBe('45.7%');
    expect(formatPercent(2.514, 'en-US')).toBe('251%');
    expect(plain(formatPercent(0.0123, 'fr-FR'))).toBe('1,23 %');
  });

  it('signs a change', () => {
    expect(formatPercent(0.5, 'en-US', true)).toBe('+50%');
    expect(formatPercent(-0.05, 'en-US', true)).toBe('-5%');
  });

  it('writes averages with one decimal', () => {
    expect(formatDecimal(12.345, 'fr-FR')).toBe('12,3');
  });

  it('does not write a little as nothing', () => {
    expect(formatDecimal(0.03, 'fr-FR')).toBe('< 0,1');
    expect(formatDecimal(0, 'fr-FR')).toBe('0');
    expect(formatDecimal(-0.03, 'fr-FR')).toBe('0');
    expect(plain(formatPercent(0.000_02, 'fr-FR'))).toBe('< 0,01 %');
    expect(formatPercent(0, 'en-US')).toBe('0%');
  });
});

describe('habits', () => {
  it('starts weeks on Monday', () => {
    expect(formatWeekday(0, 'long', 'en-US')).toBe('Monday');
    expect(formatWeekday(6, 'long', 'fr-FR')).toBe('dimanche');
  });

  it('writes hours as each language does', () => {
    expect(plain(formatHour(14, 'fr-FR'))).toBe('14 h');
    expect(plain(formatHour(14, 'en-US'))).toBe('2 PM');
  });
});

describe('days', () => {
  it('keeps the local day on both sides of midnight', () => {
    expect(toLocalDay(new Date(2026, 2, 1, 0, 0))).toBe('2026-03-01');
    expect(toLocalDay(new Date(2026, 2, 1, 23, 59, 59))).toBe('2026-03-01');
    expect(parseLocalDay('2026-03-01').getDate()).toBe(1);
    expect(parseLocalDay('2026-03-01').getHours()).toBe(0);
  });

  it('adds days across months and years', () => {
    expect(addDays('2026-03-01', -1)).toBe('2026-02-28');
    expect(addDays('2026-12-31', 1)).toBe('2027-01-01');
  });

  it('writes a day without shifting it', () => {
    expect(formatLongDate('2026-03-01', 'en-US')).toBe('March 1, 2026');
    expect(formatLongDate('2026-03-01', 'fr-FR')).toBe('1 mars 2026');
  });

  it('gives the year of a short day only when it is another one', () => {
    const now = new Date(2026, 0, 1).getTime();
    expect(formatNearDate('2026-03-01', now, 'en-US')).toBe('Mar 1');
    expect(formatNearDate('2025-12-31', now, 'en-US')).toBe('Dec 31, 2025');
  });

  it('writes the time of an instant', () => {
    expect(formatTime(new Date(2026, 2, 1, 14, 5).toISOString(), 'fr-FR')).toBe('14:05');
  });
});

describe('relative dates', () => {
  const now = new Date(2026, 2, 1, 12, 0).getTime();
  const at = (minutes: number) => new Date(now + minutes * 60_000).toISOString();

  it('speaks of the past and the future', () => {
    expect(plain(formatRelative(at(-3), now, 'fr-FR'))).toBe('il y a 3 minutes');
    expect(plain(formatRelative(at(120), now, 'fr-FR'))).toBe('dans 2 heures');
    expect(formatRelative(at(-21 * 24 * 60), now, 'en-US')).toBe('3 weeks ago');
  });

  it('says now under a minute', () => {
    expect(formatRelative(at(-0.5), now, 'en-US')).toBe('now');
    expect(formatRelative(at(0), now, 'fr-FR')).toBe('maintenant');
  });
});
