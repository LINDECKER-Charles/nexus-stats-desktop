import { barBox, barScale, labelledBars } from './bar-scale';

describe('barScale', () => {
  it.each([
    [0, 1],
    [3, 3],
    [814, 1000],
    [2486, 3000],
    [186_000, 200_000],
  ])('ends the axis of a series peaking at %i on %i', (highest, max) => {
    expect(barScale(0, highest)).toMatchObject({ min: 0, max });
  });

  it('keeps zero on the axis when a counter was corrected downwards', () => {
    expect(barScale(-900, 2486)).toEqual({
      min: -1000,
      max: 3000,
      ticks: [-1000, 0, 1000, 2000, 3000],
    });
  });

  it('hangs a series without any gain from the zero line', () => {
    expect(barScale(-3, 0)).toEqual({ min: -3, max: 0, ticks: [-3, -2, -1, 0] });
  });

  it('only uses whole numbers, from end to end', () => {
    for (const highest of [0, 1, 2, 5, 7, 9, 13, 99, 28_976_412]) {
      for (const lowest of [0, -1, -9, -900]) {
        const { min, max, ticks } = barScale(lowest, highest);
        expect(ticks[0]).toBe(min);
        expect(ticks.at(-1)).toBe(max);
        expect(ticks).toContain(0);
        expect(min).toBeLessThanOrEqual(lowest);
        expect(max).toBeGreaterThanOrEqual(highest);
        expect(ticks.every(Number.isInteger)).toBe(true);
      }
    }
  });
});

describe('barBox', () => {
  it('grows from the bottom when nothing is negative', () => {
    const scale = barScale(0, 100);
    expect(barBox(25, scale)).toEqual({ bottom: 0, height: 25 });
    expect(barBox(0, scale)).toEqual({ bottom: 0, height: 0 });
    expect(barBox(null, scale)).toEqual({ bottom: 0, height: 0 });
  });

  it('grows both ways from the zero line', () => {
    const scale = barScale(-1000, 3000);
    expect(barBox(3000, scale)).toEqual({ bottom: 25, height: 75 });
    expect(barBox(-1000, scale)).toEqual({ bottom: 0, height: 25 });
    expect(barBox(-500, scale)).toEqual({ bottom: 12.5, height: 12.5 });
    expect(barBox(null, scale)).toEqual({ bottom: 25, height: 0 });
  });

  it('hangs from the top when everything is negative', () => {
    expect(barBox(-4, barScale(-4, -1))).toEqual({ bottom: 0, height: 100 });
    expect(barBox(-1, barScale(-4, -1))).toEqual({ bottom: 75, height: 25 });
  });

  it('stays flat when every value is zero', () => {
    expect(barBox(0, barScale(0, 0))).toEqual({ bottom: 0, height: 0 });
  });
});

describe('labelledBars', () => {
  it('labels every bar when there is room', () => {
    expect([...labelledBars(3, 300, 60)].sort()).toEqual([0, 1, 2]);
  });

  it('spaces labels evenly from the most recent bar', () => {
    expect([...labelledBars(30, 300, 60)]).toEqual([29, 23, 17, 11, 5]);
  });

  it('keeps the last label when nothing fits', () => {
    expect([...labelledBars(30, 0, 60)]).toEqual([29]);
  });
});
