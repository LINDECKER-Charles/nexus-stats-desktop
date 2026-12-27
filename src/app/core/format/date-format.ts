import { isLocalDay, parseLocalDay } from './local-day';

/** Accepts an ISO instant or a `YYYY-MM-DD` local day. */
export function toDate(value: string): Date {
  return isLocalDay(value) ? parseLocalDay(value) : new Date(value);
}

export function formatLongDate(value: string, locale: string): string {
  return new Intl.DateTimeFormat(locale, { dateStyle: 'long' }).format(toDate(value));
}

/** Compact axis and list label, such as `12 déc.`. */
export function formatShortDate(value: string, locale: string): string {
  return new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'short' }).format(toDate(value));
}

/** The same with the year, when it is not the current one. */
export function formatNearDate(value: string, now: number, locale: string): string {
  const date = toDate(value);
  return date.getFullYear() === new Date(now).getFullYear()
    ? formatShortDate(value, locale)
    : new Intl.DateTimeFormat(locale, { dateStyle: 'medium' }).format(date);
}

export function formatMonth(year: number, month: number, locale: string): string {
  const date = new Date(year, month - 1, 1);
  return new Intl.DateTimeFormat(locale, { month: 'short', year: 'numeric' }).format(date);
}

export function formatTime(value: string, locale: string): string {
  return new Intl.DateTimeFormat(locale, { timeStyle: 'short' }).format(toDate(value));
}

/** 1 January 2024 was a Monday. */
export function formatWeekday(index: number, style: 'short' | 'long', locale: string): string {
  const date = new Date(2024, 0, 1 + index);
  return new Intl.DateTimeFormat(locale, { weekday: style }).format(date);
}

/** `14 h` or `2 PM`. */
export function formatHour(hour: number, locale: string): string {
  return new Intl.DateTimeFormat(locale, { hour: 'numeric' }).format(new Date(2024, 0, 1, hour));
}

const UNITS = [
  { unit: 'year', seconds: 31_536_000 },
  { unit: 'month', seconds: 2_592_000 },
  { unit: 'week', seconds: 604_800 },
  { unit: 'day', seconds: 86_400 },
  { unit: 'hour', seconds: 3_600 },
  { unit: 'minute', seconds: 60 },
] as const;

/** In full, as on Nexus Mods: `3 weeks ago`. French abbreviations read `1 m.` for a month. */
export function formatRelative(value: string, now: number, locale: string): string {
  const seconds = (toDate(value).getTime() - now) / 1000;
  const match = UNITS.find((candidate) => Math.abs(seconds) >= candidate.seconds);
  if (!match) {
    return new Intl.RelativeTimeFormat(locale, { numeric: 'auto' }).format(0, 'second');
  }
  const amount = Math.trunc(seconds / match.seconds);
  return new Intl.RelativeTimeFormat(locale).format(amount, match.unit);
}
