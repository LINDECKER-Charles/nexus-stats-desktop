/** Three digits after every separator, always the same one: `12,5` or `1,2k` could be anything. */
const GROUPED = /^\d{1,3}(?:([.,])\d{3})(?:\1\d{3})*$|^\d{1,3}(?:\s\d{3})+$/;

export type Count = number | 'empty' | 'invalid';

/** A counter copied from a page: a whole number, its thousands possibly separated. */
export function readCount(text: string): Count {
  const typed = text.trim();
  if (typed === '') {
    return 'empty';
  }
  if (!/^\d+$/.test(typed) && !GROUPED.test(typed)) {
    return 'invalid';
  }
  const value = Number(typed.replace(/\D/g, ''));
  return Number.isSafeInteger(value) ? value : 'invalid';
}

/** `null` when there is nothing to record. */
export function typedCount(text: string): number | null {
  const count = readCount(text);
  return typeof count === 'number' ? count : null;
}
