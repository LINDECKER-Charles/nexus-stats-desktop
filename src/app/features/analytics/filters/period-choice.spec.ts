import { choiceOf, periodOf, rangeProblem } from './period-choice';

const SHOWN = { first: '2026-02-01', last: '2026-03-02' };

describe('period choice', () => {
  it('goes from a tab to a period and back', () => {
    expect(periodOf('days90', SHOWN)).toEqual({ type: 'days', count: 90 });
    for (const choice of ['days7', 'days30', 'days90', 'year', 'all', 'custom'] as const) {
      expect(choiceOf(periodOf(choice, SHOWN))).toBe(choice);
    }
  });

  it('starts free dates from the days on screen', () => {
    expect(periodOf('custom', SHOWN)).toEqual({ type: 'custom', ...SHOWN });
  });

  it.each([
    ['2026-02-01', '2026-02-01', null],
    ['2026-02-02', '2026-02-01', 'order'],
    ['', '2026-02-01', 'first'],
    ['2026-02-01', '', 'last'],
    // What a date field holds while the year is being typed.
    ['0202-02-01', '2026-02-01', 'first'],
    ['2026-02-01', '0202-02-01', 'last'],
    ['2026-03-03', '2026-03-04', 'first'],
    ['2026-03-01', '2026-03-03', 'last'],
  ])('checks %s to %s', (first, last, problem) => {
    expect(rangeProblem({ first, last }, '2026-03-02')).toBe(problem);
  });
});
