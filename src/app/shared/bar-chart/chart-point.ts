export interface ChartPoint {
  /** Under the axis. */
  readonly label: string;
  /** In the tooltip and for screen readers. */
  readonly title: string;
  /** `null` when unknown, which is drawn differently from zero. */
  readonly value: number | null;
  /** Why the value is unknown, when it is not that nobody looked. */
  readonly unknown?: string;
  /** Split from a reading that covers more than this point: drawn differently too. */
  readonly estimated?: boolean;
  /** What to know about the value, one sentence each. */
  readonly notes?: readonly string[];
  /** Something happened there: a mark on the axis. Tell what in `notes`. */
  readonly marker?: 'release' | 'update';
}

/** Percentages go from 0 to 100. */
export type ChartUnit = 'count' | 'percent';
