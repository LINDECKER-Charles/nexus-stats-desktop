export const SCENARIOS = [
  'default',
  'onboarding',
  'empty',
  'error',
  'offline',
  'first-day',
  'edge-cases',
  'two-profiles',
  'ten-profiles',
] as const;

export type Scenario = (typeof SCENARIOS)[number];

const STORAGE_KEY = 'fake-scenario';

function toScenario(value: string | null): Scenario | undefined {
  return SCENARIOS.find((scenario) => scenario === value);
}

/**
 * The router drops the query string on its first redirect: the choice is remembered for the tab so
 * that a reload keeps it. `?scenario=default` goes back to the normal data.
 */
export function selectScenario(search: string, storage: Storage): Scenario {
  const requested = toScenario(new URLSearchParams(search).get('scenario'));
  if (requested) {
    storage.setItem(STORAGE_KEY, requested);
  }
  return requested ?? toScenario(storage.getItem(STORAGE_KEY)) ?? 'default';
}
