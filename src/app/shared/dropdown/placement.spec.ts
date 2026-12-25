import { placeNear, type PlacementOptions } from './placement';

const viewport = { width: 800, height: 600 };
const panel = { width: 200, height: 100 };
const below: PlacementOptions = { side: 'bottom', align: 'start', gap: 4 };

describe('placeNear', () => {
  it('opens on the requested side', () => {
    const anchor = { left: 300, top: 200, width: 100, height: 30 };
    expect(placeNear(anchor, panel, viewport, below)).toEqual({ left: 300, top: 234 });
    expect(placeNear(anchor, panel, viewport, { ...below, align: 'end' }).left).toBe(200);
    expect(placeNear(anchor, panel, viewport, { side: 'top', align: 'center', gap: 4 })).toEqual({
      left: 250,
      top: 96,
    });
    expect(placeNear(anchor, panel, viewport, { ...below, side: 'right' })).toEqual({
      left: 404,
      top: 165,
    });
  });

  it('flips when the side lacks room', () => {
    const low = { left: 300, top: 550, width: 100, height: 30 };
    expect(placeNear(low, panel, viewport, below).top).toBe(446);
    const high = { left: 300, top: 10, width: 100, height: 30 };
    expect(placeNear(high, panel, viewport, { ...below, side: 'top' }).top).toBe(44);
  });

  it('stays on screen', () => {
    const corner = { left: 790, top: 200, width: 100, height: 30 };
    expect(placeNear(corner, panel, viewport, below).left).toBe(592);
    expect(placeNear({ ...corner, left: -50 }, panel, viewport, below).left).toBe(8);
  });
});
