export interface BarScale {
  /** Value at the bottom of the plot: zero, or less when a counter was corrected downwards. */
  readonly min: number;
  /** Value at the top of the plot. */
  readonly max: number;
  /** From `min` to `max`, always including zero. */
  readonly ticks: readonly number[];
}

/** Vertical extent of a bar, in percent of the plot from its bottom. */
export interface BarBox {
  readonly bottom: number;
  readonly height: number;
}

const NICE_FACTORS = [1, 2, 2.5, 5, 10] as const;

/** Rounds the axis out to clean steps. Values are counts, so a step is never below one. */
export function barScale(lowest: number, highest: number, intervals = 4): BarScale {
  const floor = Math.min(lowest, 0);
  const ceiling = Math.max(highest, 0);
  const step = niceStep((ceiling - floor) / intervals);
  const below = Math.ceil(-floor / step);
  const above = Math.max(Math.ceil(ceiling / step), below === 0 ? 1 : 0);
  const ticks = Array.from({ length: below + above + 1 }, (_, index) => (index - below) * step);
  return { min: ticks[0] ?? 0, max: above * step, ticks };
}

function niceStep(rough: number): number {
  if (rough <= 1) {
    return 1;
  }
  const magnitude = 10 ** Math.floor(Math.log10(rough));
  const factor = NICE_FACTORS.find(
    (candidate) => candidate * magnitude >= rough && Number.isInteger(candidate * magnitude),
  );
  return (factor ?? 10) * magnitude;
}

/** Height of a value in the plot, in percent from the bottom. */
export function levelOf(value: number, { min, max }: BarScale): number {
  return ((value - min) / (max - min)) * 100;
}

/** Bars grow from the zero line, upwards or downwards. An unknown value is a flat bar on it. */
export function barBox(value: number | null, scale: BarScale): BarBox {
  const zero = levelOf(0, scale);
  const end = levelOf(value ?? 0, scale);
  return { bottom: Math.min(zero, end), height: Math.abs(end - zero) };
}

/**
 * Which bars get a label under the axis: evenly spaced and always including the last one, the most
 * recent.
 */
export function labelledBars(count: number, width: number, labelWidth: number): Set<number> {
  const slots = Math.max(Math.floor(width / labelWidth), 1);
  const stride = Math.max(Math.ceil(count / slots), 1);
  const indexes = new Set<number>();
  for (let index = count - 1; index >= 0; index -= stride) {
    indexes.add(index);
  }
  return indexes;
}
