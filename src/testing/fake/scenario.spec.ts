import { selectScenario } from './scenario';

describe('selectScenario', () => {
  beforeEach(() => {
    sessionStorage.clear();
  });

  it('remembers the scenario once the query string is gone', () => {
    expect(selectScenario('?scenario=offline', sessionStorage)).toBe('offline');
    expect(selectScenario('', sessionStorage)).toBe('offline');
    expect(selectScenario('?scenario=default', sessionStorage)).toBe('default');
  });

  it('ignores an unknown scenario', () => {
    expect(selectScenario('?scenario=nope', sessionStorage)).toBe('default');
  });
});
