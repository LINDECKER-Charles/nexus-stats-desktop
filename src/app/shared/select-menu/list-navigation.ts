/**
 * Option reached by a key press: arrows, Home, End, or the first letter of a label (cycling from
 * the current one). `null` when the key does not navigate.
 */
export function nextIndex(key: string, current: number, labels: readonly string[]): number | null {
  const last = labels.length - 1;
  if (last < 0) {
    return null;
  }
  switch (key) {
    case 'ArrowDown':
      return Math.min(current + 1, last);
    case 'ArrowUp':
      return Math.max(current - 1, 0);
    case 'Home':
      return 0;
    case 'End':
      return last;
    default:
      return key.length === 1 && key !== ' ' ? byFirstLetter(key, current, labels) : null;
  }
}

function byFirstLetter(letter: string, current: number, labels: readonly string[]): number | null {
  const wanted = letter.toLocaleLowerCase();
  for (let step = 1; step <= labels.length; step++) {
    const index = (Math.max(current, -1) + step) % labels.length;
    if (labels[index]?.toLocaleLowerCase().startsWith(wanted)) {
      return index;
    }
  }
  return null;
}
