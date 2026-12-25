export function formatNumber(value: number, locale: string): string {
  return new Intl.NumberFormat(locale).format(value);
}

export function formatGain(value: number, locale: string): string {
  return new Intl.NumberFormat(locale, { signDisplay: 'exceptZero' }).format(value);
}

interface Scale {
  readonly size: number;
  readonly suffix: string;
}

const SCALES: readonly Scale[] = [
  { size: 1e3, suffix: 'k' },
  { size: 1e6, suffix: 'm' },
  { size: 1e9, suffix: 'b' },
];

/** Nexus Mods style: `5.2k`, `425.2k`, `2m`, with the decimal separator of the language. */
export function formatCompact(value: number, locale: string): string {
  // Rounded first, so that 999 999 reads "1m" and not "1000k".
  const scale = SCALES.findLast(({ size }) => Math.abs(value) >= size * 0.999_95);
  if (!scale || Math.abs(value) < 1_000) {
    return formatNumber(value, locale);
  }
  const scaled = new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(
    value / scale.size,
  );
  return `${scaled}${scale.suffix}`;
}
