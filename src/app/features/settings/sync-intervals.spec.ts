import { durationOf, syncIntervals } from './sync-intervals';

describe('synchronisation intervals', () => {
  it('offers the usual values once', () => {
    expect(syncIntervals(30)).toEqual([15, 30, 60, 120, 240, 720]);
  });

  it('keeps an unusual value selectable, in its place', () => {
    expect(syncIntervals(45)).toEqual([15, 30, 45, 60, 120, 240, 720]);
  });

  it('counts in hours when it falls right', () => {
    expect(durationOf(15)).toEqual({ unit: 'units.minutes', count: 15 });
    expect(durationOf(90)).toEqual({ unit: 'units.minutes', count: 90 });
    expect(durationOf(60)).toEqual({ unit: 'units.hours', count: 1 });
    expect(durationOf(720)).toEqual({ unit: 'units.hours', count: 12 });
  });
});
