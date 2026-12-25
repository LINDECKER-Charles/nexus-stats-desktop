type Snapshot = readonly number[];

/** Rounding of a fractional layout is not a move. */
const TOLERANCE = 1;

function snapshot(anchor: Element, window: Window): Snapshot {
  const { left, top, width, height } = anchor.getBoundingClientRect();
  return [left, top, width, height, window.innerWidth, window.innerHeight];
}

/**
 * Reports once that an element moved, was hidden or that the window was resized. It is compared on
 * every frame because scroll events do not leave the shadow tree of `ion-content`.
 *
 * @returns a function that stops watching.
 */
export function watchAnchor(anchor: Element, window: Window, onMoved: () => void): () => void {
  const initial = snapshot(anchor, window);
  let frame = window.requestAnimationFrame(check);

  function check(): void {
    const current = snapshot(anchor, window);
    if (initial.some((value, index) => Math.abs(value - (current[index] ?? 0)) > TOLERANCE)) {
      onMoved();
      return;
    }
    frame = window.requestAnimationFrame(check);
  }

  return () => {
    window.cancelAnimationFrame(frame);
  };
}
