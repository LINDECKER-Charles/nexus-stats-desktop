// `YYYY-MM-DD` values are local calendar days. `new Date(day)` would read them as UTC midnight
// and `toISOString()` would write the UTC day: both are off by one around midnight.

const DAY_PATTERN = /^(\d{4})-(\d{2})-(\d{2})$/;

export function isLocalDay(value: string): boolean {
  return DAY_PATTERN.test(value);
}

export function parseLocalDay(day: string): Date {
  const match = DAY_PATTERN.exec(day);
  if (!match) {
    throw new RangeError(`Not a YYYY-MM-DD day: ${day}`);
  }
  return new Date(Number(match[1]), Number(match[2]) - 1, Number(match[3]));
}

export function toLocalDay(date: Date): string {
  const month = String(date.getMonth() + 1).padStart(2, '0');
  const dayOfMonth = String(date.getDate()).padStart(2, '0');
  return `${date.getFullYear()}-${month}-${dayOfMonth}`;
}

export function addDays(day: string, days: number): string {
  const date = parseLocalDay(day);
  date.setDate(date.getDate() + days);
  return toLocalDay(date);
}
