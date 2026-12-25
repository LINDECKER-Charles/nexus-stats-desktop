export interface Box {
  readonly left: number;
  readonly top: number;
  readonly width: number;
  readonly height: number;
}

export type Size = Pick<Box, 'width' | 'height'>;

export interface PlacementOptions {
  readonly side: 'top' | 'bottom' | 'right';
  readonly align: 'start' | 'center' | 'end';
  readonly gap: number;
}

const VIEWPORT_MARGIN = 8;

function clamp(value: number, max: number): number {
  return Math.max(VIEWPORT_MARGIN, Math.min(value, max));
}

function alignX(anchor: Box, panel: Size, align: PlacementOptions['align']): number {
  switch (align) {
    case 'start':
      return anchor.left;
    case 'end':
      return anchor.left + anchor.width - panel.width;
    case 'center':
      return anchor.left + (anchor.width - panel.width) / 2;
  }
}

/** Position of a floating panel: flips to the opposite side when it lacks room, stays on screen. */
export function placeNear(
  anchor: Box,
  panel: Size,
  viewport: Size,
  { side, align, gap }: PlacementOptions,
): Pick<Box, 'left' | 'top'> {
  const maxLeft = viewport.width - panel.width - VIEWPORT_MARGIN;
  const maxTop = viewport.height - panel.height - VIEWPORT_MARGIN;
  if (side === 'right') {
    return {
      left: clamp(anchor.left + anchor.width + gap, maxLeft),
      top: clamp(anchor.top + (anchor.height - panel.height) / 2, maxTop),
    };
  }
  const above = anchor.top - panel.height - gap;
  const below = anchor.top + anchor.height + gap;
  const fitsAbove = above >= VIEWPORT_MARGIN;
  const fitsBelow = below <= maxTop;
  const top =
    side === 'top'
      ? fitsAbove || !fitsBelow
        ? above
        : below
      : fitsBelow || !fitsAbove
        ? below
        : above;
  return { left: clamp(alignX(anchor, panel, align), maxLeft), top: clamp(top, maxTop) };
}
